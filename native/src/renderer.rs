//! Hardware render path shared by the Mac layer and Windows' layered-window bitmap.
use crate::{
    animation::{Pose, PETS},
    rig::rig,
};
use glam::DVec3;
use wgpu::{self as w, util::DeviceExt};

const SIDE: u32 = 320;
const SIZE: w::Extent3d = w::Extent3d {
    width: SIDE,
    height: SIDE,
    depth_or_array_layers: 1,
};
const FORMAT: w::TextureFormat = w::TextureFormat::Bgra8Unorm;
const DEPTH: w::TextureFormat = w::TextureFormat::Depth24Plus;
const BYTES: u64 = (SIDE * SIDE * 4) as u64;
const SAMPLES: u32 = 4;
type Instance = [[f32; 4]; 7];
const CAPACITY: usize = 128;

struct Mesh {
    vertices: w::Buffer,
    indices: w::Buffer,
    count: u32,
}
impl Mesh {
    fn new(d: &w::Device, steps: u16) -> Self {
        let mut vertices = Vec::new();
        let mut indices = Vec::new();
        let rings = steps / 2;
        for j in 0..=rings {
            let lat = std::f64::consts::PI * (j as f64 / rings as f64 - 0.5);
            for i in 0..steps {
                let a = std::f64::consts::TAU * i as f64 / steps as f64;
                vertices.push([
                    (a.sin() * lat.cos()) as f32,
                    lat.sin() as f32,
                    (a.cos() * lat.cos()) as f32,
                ]);
                if j < rings {
                    let u = i + j * steps;
                    let v = (i + 1) % steps + j * steps;
                    indices.extend([u, v, u + steps, v, v + steps, u + steps]);
                }
            }
        }
        let buf = |usage, contents| {
            d.create_buffer_init(&w::util::BufferInitDescriptor {
                label: None,
                contents,
                usage,
            })
        };
        Self {
            vertices: buf(w::BufferUsages::VERTEX, bytemuck::cast_slice(&vertices)),
            indices: buf(w::BufferUsages::INDEX, bytemuck::cast_slice(&indices)),
            count: indices.len() as u32,
        }
    }
}
struct Readback {
    texture: w::Texture,
    buffer: w::Buffer,
}
pub struct Renderer {
    device: w::Device,
    queue: w::Queue,
    pipeline: w::RenderPipeline,
    meshes: [Mesh; 3],
    buffer: w::Buffer,
    data: Vec<Instance>,
    color: w::TextureView,
    depth: w::TextureView,
    #[cfg(target_os = "macos")]
    surface: Option<(w::Surface<'static>, w::SurfaceConfiguration)>,
    readback: Option<Readback>,
}
fn vector(v: DVec3, w: f64) -> [f32; 4] {
    v.as_vec3().extend(w as f32).to_array()
}

impl Renderer {
    pub fn offscreen() -> Result<Self, String> {
        let instance = w::Instance::new(&w::InstanceDescriptor::default());
        Self::new(&instance, None)
    }
    #[cfg(target_os = "macos")]
    pub(crate) unsafe fn layer(layer: *mut std::ffi::c_void) -> Result<Self, String> {
        let instance = w::Instance::new(&w::InstanceDescriptor {
            backends: w::Backends::METAL,
            ..Default::default()
        });
        // The AppKit host owns this CAMetalLayer until after ac_free.
        let surface = unsafe {
            instance.create_surface_unsafe(w::SurfaceTargetUnsafe::CoreAnimationLayer(layer))
        }
        .map_err(|e| e.to_string())?;
        Self::new(&instance, Some(surface))
    }
    fn new(instance: &w::Instance, surface: Option<w::Surface<'static>>) -> Result<Self, String> {
        let adapter = pollster::block_on(instance.request_adapter(&w::RequestAdapterOptions {
            power_preference: w::PowerPreference::LowPower,
            compatible_surface: surface.as_ref(),
            force_fallback_adapter: false,
        }))
        .ok_or("No compatible graphics adapter")?;
        let (device, queue) =
            pollster::block_on(adapter.request_device(&w::DeviceDescriptor::default(), None))
                .map_err(|e| e.to_string())?;
        #[cfg(target_os = "macos")]
        let surface = if let Some(surface) = surface {
            let mut config = surface
                .get_default_config(&adapter, SIDE, SIDE)
                .ok_or("No layer configuration")?;
            config.format = FORMAT;
            // In this wgpu Metal backend PostMultiplied selects a nonopaque
            // CAMetalLayer. MSAA resolves the transparent background into
            // coverage-weighted RGB as required by Core Animation.
            config.alpha_mode = w::CompositeAlphaMode::PostMultiplied;
            surface.configure(&device, &config);
            Some((surface, config))
        } else {
            None
        };
        let shader = device.create_shader_module(w::include_wgsl!("pet.wgsl"));
        let vertex_attributes = w::vertex_attr_array![0 => Float32x3];
        let instance_attributes = w::vertex_attr_array![
            1 => Float32x4, 2 => Float32x4, 3 => Float32x4, 4 => Float32x4,
            5 => Float32x4, 6 => Float32x4, 7 => Float32x4
        ];
        let pipeline = device.create_render_pipeline(&w::RenderPipelineDescriptor {
            label: Some("Pet"),
            layout: None,
            vertex: w::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[
                    w::VertexBufferLayout {
                        array_stride: 12,
                        step_mode: w::VertexStepMode::Vertex,
                        attributes: &vertex_attributes,
                    },
                    w::VertexBufferLayout {
                        array_stride: size_of::<Instance>() as u64,
                        step_mode: w::VertexStepMode::Instance,
                        attributes: &instance_attributes,
                    },
                ],
            },
            primitive: w::PrimitiveState {
                cull_mode: Some(w::Face::Back),
                ..Default::default()
            },
            depth_stencil: Some(w::DepthStencilState {
                format: DEPTH,
                depth_write_enabled: true,
                depth_compare: w::CompareFunction::Less,
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: w::MultisampleState {
                count: SAMPLES,
                ..Default::default()
            },
            fragment: Some(w::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(FORMAT.into())],
            }),
            multiview: None,
            cache: None,
        });
        let view = |format| {
            device
                .create_texture(&w::TextureDescriptor {
                    label: None,
                    size: SIZE,
                    mip_level_count: 1,
                    sample_count: SAMPLES,
                    dimension: w::TextureDimension::D2,
                    format,
                    usage: w::TextureUsages::RENDER_ATTACHMENT,
                    view_formats: &[],
                })
                .create_view(&Default::default())
        };
        let color = view(FORMAT);
        let depth = view(DEPTH);
        let meshes = [40, 24, 16].map(|n| Mesh::new(&device, n));
        let buffer = device.create_buffer(&w::BufferDescriptor {
            label: None,
            size: (CAPACITY * size_of::<Instance>()) as u64,
            usage: w::BufferUsages::COPY_DST | w::BufferUsages::VERTEX,
            mapped_at_creation: false,
        });
        let readback = surface.is_none().then(|| Readback {
            texture: device.create_texture(&w::TextureDescriptor {
                label: None,
                size: SIZE,
                mip_level_count: 1,
                sample_count: 1,
                dimension: w::TextureDimension::D2,
                format: FORMAT,
                usage: w::TextureUsages::RENDER_ATTACHMENT | w::TextureUsages::COPY_SRC,
                view_formats: &[],
            }),
            buffer: device.create_buffer(&w::BufferDescriptor {
                label: None,
                size: BYTES,
                usage: w::BufferUsages::MAP_READ | w::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
        });
        Ok(Self {
            device,
            queue,
            pipeline,
            meshes,
            buffer,
            data: Vec::with_capacity(CAPACITY),
            color,
            depth,
            #[cfg(target_os = "macos")]
            surface,
            readback,
        })
    }
    fn draw(
        &mut self,
        pet: usize,
        pose: &Pose,
        target: &w::TextureView,
    ) -> Result<w::CommandEncoder, String> {
        let model = rig(PETS.get(pet).ok_or("Unknown pet")?.0, pose);
        self.data.clear();
        let mut ends = [0; 3];
        for (mesh, end) in ends.iter_mut().enumerate() {
            for part in &model.parts {
                let radius = part.size.max_element();
                let level = if radius > 13. {
                    0
                } else if radius > 4. {
                    1
                } else {
                    2
                };
                if level != mesh {
                    continue;
                }
                let colour = DVec3::new(
                    (part.col >> 16) as f64,
                    ((part.col >> 8) & 255) as f64,
                    (part.col & 255) as f64,
                ) / 255.;
                for border in [1.95, 0.] {
                    if border > 0. && radius < 4. {
                        continue;
                    }
                    self.data.push([
                        vector(part.basis.x_axis, part.origin.x),
                        vector(part.basis.y_axis, part.origin.y),
                        vector(part.basis.z_axis, part.origin.z),
                        vector(part.size, part.taper),
                        vector(colour, part.curve),
                        vector(model.head, part.mat as f64),
                        vector(model.body, border),
                    ]);
                }
            }
            *end = self.data.len() as u32;
        }
        if self.data.len() > CAPACITY {
            return Err("Rig exceeds instance buffer".into());
        }
        self.queue
            .write_buffer(&self.buffer, 0, bytemuck::cast_slice(&self.data));
        let mut encoder = self.device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&w::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(w::RenderPassColorAttachment {
                    view: &self.color,
                    resolve_target: Some(target),
                    ops: w::Operations {
                        load: w::LoadOp::Clear(w::Color::TRANSPARENT),
                        store: w::StoreOp::Discard,
                    },
                })],
                depth_stencil_attachment: Some(w::RenderPassDepthStencilAttachment {
                    view: &self.depth,
                    depth_ops: Some(w::Operations {
                        load: w::LoadOp::Clear(1.),
                        store: w::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_vertex_buffer(1, self.buffer.slice(..));
            let mut start = 0;
            for (mesh, end) in self.meshes.iter().zip(ends) {
                pass.set_vertex_buffer(0, mesh.vertices.slice(..));
                pass.set_index_buffer(mesh.indices.slice(..), w::IndexFormat::Uint16);
                pass.draw_indexed(0..mesh.count, 0, start..end);
                start = end;
            }
        }
        Ok(encoder)
    }
    #[cfg(target_os = "macos")]
    pub(crate) fn present(&mut self, pet: usize, pose: &Pose) -> Result<(), String> {
        let (surface, config) = self.surface.as_ref().ok_or("No Metal layer")?;
        let frame = match surface.get_current_texture() {
            Ok(frame) => frame,
            Err(w::SurfaceError::Timeout) => return Ok(()),
            Err(w::SurfaceError::Outdated | w::SurfaceError::Lost) => {
                surface.configure(&self.device, config);
                surface.get_current_texture().map_err(|e| e.to_string())?
            }
            Err(e) => return Err(e.to_string()),
        };
        let encoder = self.draw(pet, pose, &frame.texture.create_view(&Default::default()))?;
        self.queue.submit([encoder.finish()]);
        frame.present();
        Ok(())
    }
    /// Premultiplied, top-down BGRA suitable for UpdateLayeredWindow.
    pub fn pixels(&mut self, pet: usize, pose: &Pose, output: &mut [u8]) -> Result<(), String> {
        if output.len() != BYTES as usize {
            return Err("Expected a 320x320 BGRA bitmap".into());
        }
        let view = self
            .readback
            .as_ref()
            .ok_or("No readback target")?
            .texture
            .create_view(&Default::default());
        let mut encoder = self.draw(pet, pose, &view)?;
        let read = self.readback.as_ref().unwrap();
        encoder.copy_texture_to_buffer(
            read.texture.as_image_copy(),
            w::TexelCopyBufferInfo {
                buffer: &read.buffer,
                layout: w::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(SIDE * 4),
                    rows_per_image: None,
                },
            },
            SIZE,
        );
        self.queue.submit([encoder.finish()]);
        let slice = read.buffer.slice(..);
        let (tx, rx) = std::sync::mpsc::sync_channel(1);
        slice.map_async(w::MapMode::Read, move |r| {
            let _ = tx.send(r);
        });
        self.device.poll(w::Maintain::Wait);
        rx.recv()
            .map_err(|e| e.to_string())?
            .map_err(|e| e.to_string())?;
        output.copy_from_slice(&slice.get_mapped_range());
        read.buffer.unmap();
        Ok(())
    }
}
