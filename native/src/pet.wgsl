// Instance columns carry the orthonormal basis, with translation in w.
// Depth is partitioned so the entire cream outline sits behind the coloured rig.
struct Vertex {
    @builtin(position) clip: vec4f,
    @location(0) local: vec3f,
    @location(1) normal: vec3f,
    @location(2) pos: vec3f,
    @location(3) @interpolate(flat) colour: vec3f,
    @location(4) @interpolate(flat) head: vec4f,
    @location(5) @interpolate(flat) body: vec4f,
}

@vertex fn vs(@location(0) sphere:vec3f, @location(1) x:vec4f, @location(2) y:vec4f,
              @location(3) z:vec4f, @location(4) size:vec4f, @location(5) pigment:vec4f,
              @location(6) head:vec4f, @location(7) body:vec4f) -> Vertex {
    let basis=mat3x3f(x.xyz,y.xyz,z.xyz);
    let origin=vec3f(x.w,y.w,z.w);
    let w=1.-sphere.y*size.w;
    var point=size.xyz*sphere*vec3f(w,1,w);
    var n=sphere/vec3f(w,1,w);
    n.y+=size.w*dot(sphere.xz,sphere.xz)/w;
    n/=size.xyz;
    point.z+=pigment.w*sphere.y*sphere.y;
    n.y-=n.z*2.*pigment.w*sphere.y/size.y;
    let normal=normalize(basis*n);
    let pos=origin+basis*point;
    let depth=select(0.25,0.75,body.w>0.)-pos.z/384.;
    let clip=vec4f((pos.xy+normal.xy*body.w)/64.,depth,1.);
    return Vertex(clip,sphere,normal,pos,pigment.xyz,head,body);
}

fn spot(p:vec2f,c:vec2f,r:vec2f)->f32 {
    return 1.-smoothstep(.965,1.035,length((p-c)/r));
}

@fragment fn fs(v:Vertex)->@location(0) vec4f {
    if v.body.w>0. {return vec4f(1.,.996,.968,1.);}
    let n=normalize(v.normal);
    var base=v.colour;
    let material=i32(v.head.w);
    let local=v.local;
    let q=vec2f(abs(local.x),local.y);
    let front=smoothstep(0.,.2,local.z);
    let ivory=vec3f(1.,.943,.813);
    if material==1 || material==2 {
        let edge=-.41+.38*smoothstep(.13,.92,q.x)+.08*sin(q.x*7.);
        let cheek=1.-smoothstep(edge-.018,edge+.018,q.y);
        base=mix(base,ivory,cheek*smoothstep(-.32,.32,local.z));
        if material==1 {
            let mask=vec2f(q.x+.36*q.y,q.y);
            base=mix(base,vec3f(.46,.174,.128),spot(mask,vec2f(.435,-.2),vec2f(.293,.37))*front);
            base=mix(base,ivory,spot(vec2f(q.x,q.y+.36*q.x),vec2f(.5,.51),vec2f(.185,.093))*front);
        }
    }
    if material==3 {base=mix(base,ivory,spot(q,vec2f(0,-.64),vec2f(.91,.54))*front);}
    if material==4 {base=mix(base,ivory,smoothstep(.54,.57,local.y));}
    if material==5 {base=mix(base,vec3f(.56,.189,.094),smoothstep(-.1,.09,sin(local.y*11.8+.85)));}
    if material==6 {base=mix(base,ivory,1.-smoothstep(-.2,-.16,local.y));}
    if material==7 {base=mix(base,ivory,smoothstep(.24,.29,local.z-.48*local.y));}
    if material==8 {base=mix(base,vec3f(.325,.174,.155),1.-smoothstep(-.35,-.30,local.y));}
    if material==11 {
        base=mix(vec3f(.235,.128,.12),base,smoothstep(-.08,.08,sin(local.z*12.5+.6)));
    }
    if material==12 {
        let m=vec3f(q,local.z);
        let d=min(distance(m,vec3f(.46,.79,.4))-.21,
                  min(distance(m,vec3f(.77,.62,-.15))-.19,distance(m,vec3f(.36,.70,-.62))-.225));
        let ink=max(1.-smoothstep(.018,.038,q.x),1.-smoothstep(-.012,.012,d));
        base=mix(base,vec3f(.14,.09,.145),ink);
    }
    if material==13 || material==14 {
        // A light lower jaw and a soft V of colour around the muzzle.
        let jaw=-.31+.12*smoothstep(.12,.78,q.x);
        base=mix(base,ivory,1.-smoothstep(jaw-.015,jaw+.015,q.y));
        let mark=spot(vec2f(q.x,q.y+.45*q.x), vec2f(.24,.57), vec2f(.14,.065));
        base=mix(base,select(vec3f(.98,.82,.36),vec3f(.83,1.,.56),material==13),mark*front);
    }
    if material==15 {
        // The two brow arches meet the broad lower cheek in a heart-shaped mask.
        let brow=spot(q,vec2f(.337,.044),vec2f(.475,.593));
        let cheek=spot(q,vec2f(0.,-.32),vec2f(.82,.537));
        base=mix(base,vec3f(1.,.795,.538),max(brow,cheek)*front);
    }
    if material==9 {return vec4f(base,1.);}
    let light=normalize(vec3f(-.48,.79,.62));
    let key=dot(n,light);
    var shade=.76+.24*key+.09*smoothstep(-.3,.55,key);
    let dh=v.head.xyz-v.pos;
    let db=v.body.xyz-v.pos;
    let ah=clamp(1.-(length(dh)-18.)/13.,0.,1.)*max(0.,dot(n,normalize(dh)));
    let ab=clamp(1.-(length(db)-14.)/12.,0.,1.)*max(0.,dot(n,normalize(db)));
    shade*=1.-.29*ah-.22*ab;
    let rim=pow(max(0.,1.-abs(n.z)),3.);
    let spec=pow(max(0.,dot(n,normalize(light+vec3f(0,0,1)))),select(13.,54.,material==10));
    let tint=mix(vec3f(1.,.90,.91),vec3f(1.,.997,.99),smoothstep(-.8,.66,key));
    var rgb=base*tint*shade+(.08+.11*max(0.,n.y))*rim*vec3f(1.,.87,.76);
    rgb+=vec3f(spec*select(.076,.5,material==10))+.042*max(0.,-n.y)*vec3f(1.,.69,.51);
    if material==10 {rgb+=.095*smoothstep(.15,.9,-n.y)*vec3f(1.,.61,.34);}
    return vec4f(rgb,1.);
}
