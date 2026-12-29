// AnimalCursor miniature 3D rigs. Right-handed, +Y up, +Z toward the viewer.
// Each joint carries an orthonormal basis plus its centre in camera space.
(() => {
  'use strict';
  const {sin,cos,abs,max,min,PI,sqrt}=Math;
  const vertex=`#version 300 es
    precision highp float;
    layout(location=0) in vec3 sphere;
    uniform mat3 basis;
    uniform vec3 origin, radii;
    uniform float taper, border, curve;
    out vec3 local, normal, pos;
    void main(){
      local=sphere;
      float w=1.-sphere.y*taper;
      vec3 point=radii*sphere*vec3(w,1,w);
      vec3 n=sphere/vec3(w,1,w);
      n.y+=taper*dot(sphere.xz,sphere.xz)/w;
      n/=radii;
      point.z+=curve*sphere.y*sphere.y;
      n.y-=n.z*2.*curve*sphere.y/radii.y;
      normal=normalize(basis*n);
      pos=origin+basis*point;
      gl_Position=vec4((pos.xy+normal.xy*border)/64.,-pos.z/96.,1.);
    }`;
  const fragment=`#version 300 es
    precision highp float;
    in vec3 local, normal, pos;
    uniform vec3 colour, head, body;
    uniform int material;
    uniform float border;
    out vec4 pixel;
    float spot(vec2 p,vec2 c,vec2 r){
      float d=length((p-c)/r);
      return 1.-smoothstep(.965,1.035,d);
    }
    void main(){
      if(border>0.){pixel=vec4(1.,.996,.968,1.);return;}
      vec3 n=normalize(normal), base=colour;
      vec2 q=vec2(abs(local.x),local.y);
      float front=smoothstep(.0,.2,local.z);
      vec3 ivory=vec3(1.,.943,.813);
      if(material==1 || material==2){
        // A continuous cheek pattern that wraps around both sides of the head.
        float edge=-.41+.38*smoothstep(.13,.92,q.x)+.08*sin(q.x*7.);
        float cheek=1.-smoothstep(edge-.018,edge+.018,q.y);
        base=mix(base,ivory,cheek*smoothstep(-.32,.32,local.z));
        if(material==1){
          vec2 mask=vec2(q.x+.36*q.y,q.y);
          base=mix(base,vec3(.46,.174,.128),spot(mask,vec2(.435,-.2),vec2(.293,.37))*front);
          base=mix(base,ivory,spot(vec2(q.x,q.y+.36*q.x),vec2(.5,.51),vec2(.185,.093))*front);
        }
      }
      if(material==3){
        base=mix(base,ivory,spot(q,vec2(0,-.64),vec2(.91,.54))*front);
      }
      if(material==4)base=mix(base,ivory,smoothstep(.54,.57,local.y));
      if(material==5)base=mix(base,vec3(.56,.189,.094),smoothstep(-.1,.09,sin(local.y*11.8+.85)));
      if(material==6)base=mix(base,ivory,1.-smoothstep(-.2,-.16,local.y));
      if(material==7)base=mix(base,ivory,smoothstep(.24,.29,local.z-.48*local.y));
      if(material==8)base=mix(base,vec3(.325,.174,.155),1.-smoothstep(-.35,-.30,local.y));
      if(material==9){pixel=vec4(base,1.);return;}
      vec3 light=normalize(vec3(-.48,.79,.62));
      float key=dot(n,light);
      float shade=.76+.24*key+.09*smoothstep(-.3,.55,key);
      // Soft proximity shadows under the chin, at the roots of the ears and on paws.
      vec3 dh=head-pos, db=body-pos;
      float ah=clamp(1.-(length(dh)-18.)/13.,0.,1.)*max(0.,dot(n,normalize(dh)));
      float ab=clamp(1.-(length(db)-14.)/12.,0.,1.)*max(0.,dot(n,normalize(db)));
      shade*=1.-.29*ah-.22*ab;
      float rim=pow(1.-abs(n.z),3.);
      float spec=pow(max(0.,dot(n,normalize(light+vec3(0,0,1)))),material==10?54.:13.);
      vec3 tint=mix(vec3(1.,.90,.91),vec3(1.,.997,.99),smoothstep(-.8,.66,key));
      vec3 rgb=base*tint*shade+(.08+.11*max(0.,n.y))*rim*vec3(1.,.87,.76);
      rgb+=spec*(material==10?.5:.076)+.042*max(0.,-n.y)*vec3(1.,.69,.51);
      if(material==10)rgb+=.095*smoothstep(.15,.9,-n.y)*vec3(1.,.61,.34);
      pixel=vec4(rgb,1.);
    }`;

  const rx=a=>[1,0,0,0,cos(a),sin(a),0,-sin(a),cos(a)];
  const ry=a=>[cos(a),0,-sin(a),0,1,0,sin(a),0,cos(a)];
  const rz=a=>[cos(a),sin(a),0,-sin(a),cos(a),0,0,0,1];
  const apply=(m,x,y,z)=>[m[0]*x+m[3]*y+m[6]*z,m[1]*x+m[4]*y+m[7]*z,m[2]*x+m[5]*y+m[8]*z];
  const mul=(m,b)=>[...apply(m,b[0],b[1],b[2]),...apply(m,b[3],b[4],b[5]),...apply(m,b[6],b[7],b[8])];
  function joint(parent,x,y,z,rotation){
    const p=apply(parent.m,x,y,z);
    return {o:[parent.o[0]+p[0],parent.o[1]+p[1],parent.o[2]+p[2]],m:rotation?mul(parent.m,rotation):parent.m};
  }
  const colors=new Map();
  function rgb(hex){
    if(!colors.has(hex))colors.set(hex,[(hex>>16)/255,((hex>>8)&255)/255,(hex&255)/255]);
    return colors.get(hex);
  }
  // A reusable unit sphere. Taper and its derivative are applied by the vertex shader.
  function mesh(gl,steps){
    const vertices=[],indices=[],rings=steps/2;
    for(let j=0;j<=rings;j++){
      const lat=PI*(j/rings-.5);
      for(let i=0;i<steps;i++){
        const a=2*PI*i/steps;
        vertices.push(sin(a)*cos(lat),sin(lat),cos(a)*cos(lat));
        if(j<rings){
          const u=i+j*steps,v=(i+1)%steps+j*steps;
          indices.push(u,v,u+steps,v,v+steps,u+steps);
        }
      }
    }
    const vao=gl.createVertexArray();gl.bindVertexArray(vao);
    gl.bindBuffer(gl.ARRAY_BUFFER,gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER,new Float32Array(vertices),gl.STATIC_DRAW);
    gl.vertexAttribPointer(0,3,gl.FLOAT,false,0,0);gl.enableVertexAttribArray(0);
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER,gl.createBuffer());
    gl.bufferData(gl.ELEMENT_ARRAY_BUFFER,new Uint16Array(indices),gl.STATIC_DRAW);
    return {vao,count:indices.length};
  }
  function renderer(canvas){
    const gl=canvas.getContext('webgl2',{alpha:true,antialias:true,premultipliedAlpha:true});
    if(!gl)return null;
    const program=gl.createProgram();
    for(const [kind,src] of [[gl.VERTEX_SHADER,vertex],[gl.FRAGMENT_SHADER,fragment]]){
      const shader=gl.createShader(kind);gl.shaderSource(shader,src);gl.compileShader(shader);
      if(!gl.getShaderParameter(shader,gl.COMPILE_STATUS))throw new Error(gl.getShaderInfoLog(shader));
      gl.attachShader(program,shader);gl.deleteShader(shader);
    }
    gl.linkProgram(program);
    if(!gl.getProgramParameter(program,gl.LINK_STATUS))throw new Error(gl.getProgramInfoLog(program));
    gl.useProgram(program);
    const u={};
    for(const name of ['basis','origin','radii','colour','material','border','taper','curve','head','body'])
      u[name]=gl.getUniformLocation(program,name);
    const fine=mesh(gl,40),medium=mesh(gl,24),small=mesh(gl,16);
    gl.enable(gl.DEPTH_TEST);gl.enable(gl.CULL_FACE);
    gl.clearColor(0,0,0,0);
    return function render(model){
      gl.viewport(0,0,canvas.width,canvas.height);
      gl.clear(gl.COLOR_BUFFER_BIT|gl.DEPTH_BUFFER_BIT);
      gl.uniform3fv(u.head,model.head.o);gl.uniform3fv(u.body,model.body.o);
      for(const border of [1.95,0]){
        if(!border)gl.clear(gl.DEPTH_BUFFER_BIT);
        gl.uniform1f(u.border,border);
        for(const part of model.parts){
          const {frame,size,col,mat,taper}=part;
          const radius=max(...size);
          if(border&&radius<4)continue;
          const mesh=radius>13?fine:radius>4?medium:small;
          gl.bindVertexArray(mesh.vao);
          gl.uniformMatrix3fv(u.basis,false,frame.m);gl.uniform3fv(u.origin,frame.o);
          gl.uniform3fv(u.radii,size);gl.uniform1f(u.taper,taper);gl.uniform1f(u.curve,part.curve);
          if(!border){gl.uniform3fv(u.colour,rgb(col));gl.uniform1i(u.material,mat)}
          gl.drawElements(gl.TRIANGLES,mesh.count,gl.UNSIGNED_SHORT,0);
        }
      }
    };
  }
  const coats={
    redpanda:[0xf27833,0x552e2c,0x442323],
    bunny:[0xfff6ee,0xfff4e9,0xffe9dc],
    otter:[0xb77549,0xab6741,0x693d2c],
    fox:[0xff922b,0xf68526,0x56312a],
    duck:[0xffdf39,0xffd22c,0xff8c17],
    capybara:[0xdba160,0xc58a53,0x845134]
  };
  // One set of poses drives the desktop, playground and transparent strip exporter.
  const clips=window.petClips=Object.freeze({
    idle:2.4,walk:1.05,run:.52,spin:1.05,roll:1.15,hop:.82,pounce:1.2,
    wave:1.65,swat:.52,doubleSwat:.76,stretch:1.8,sit:2.2,nap:3,wake:1.35,
    sniff:1.45,lookAround:2.35,shy:1.7,wiggle:1.4,dizzy:1.9,shake:1.05,yawn:1.95
  });
  const clamp=x=>min(1,max(0,x));
  const smooth=x=>{x=clamp(x);return x*x*(3-2*x)};
  const tau=2*PI;
  function pose(s,name,u){
    const beat=sin(PI*u)**2, cycle=tau*u;
    const hold=smooth(u*5)*smooth((1-u)*5);
    const peak=(centre,width)=>smooth(1-abs(u-centre)/width);
    switch(name){
      case 'spin':
        s.turn=tau*smooth((u-.09)/.82);
        s.leap=6*beat;s.lean=.22*sin(cycle)*hold;s.lift=beat;s.wag=.4*sin(cycle);break;
      case 'roll':
        s.bank=-tau*smooth((u-.1)/.8);s.curl=hold;s.leap=8*beat;s.squint=hold;break;
      case 'hop':
        s.leap=14*peak(.5,.32)-4*(peak(.15,.14)+peak(.85,.14));
        s.lift=beat;s.nod=-.25*sin(cycle)*hold;s.ears=.34*beat;break;
      case 'pounce':
        s.crouch=peak(.24,.23)+.72*peak(.8,.18);s.leap=10*peak(.56,.26);
        s.reach=peak(.65,.32);s.wag=.5*sin(4*cycle)*peak(.23,.23);s.nod=-.28*peak(.52,.2);break;
      case 'wave':
        s.sit=hold;s.wave=hold;s.fan=hold*sin(3*cycle);s.tilt=-.18*hold;break;
      case 'swat':s.strike=peak(.38,.37);s.lean=.15*beat;break;
      case 'doubleSwat':s.strike=peak(.28,.27);s.other=peak(.7,.27);s.lean=.19*sin(cycle)*hold;break;
      case 'stretch':
        s.bow=beat;s.reach=beat;s.squint=beat;s.ears=.26*beat;break;
      case 'sit':s.sit=hold;s.tilt=.15*sin(cycle)*hold;break;
      case 'nap':s.rest=1;s.sleep=true;break;
      case 'wake':
        s.bow=.8*peak(.38,.36);s.reach=peak(.4,.38);s.squint=peak(.21,.23);
        s.nod=-.26*peak(.76,.23);s.ears=.27*sin(cycle*3)*beat;break;
      case 'sniff':
        s.nod=hold*(.42+.13*sin(4*cycle));s.crouch=.58*hold;
        s.peek=.39*sin(cycle)*hold;s.ears=.15*sin(cycle*4)*hold;break;
      case 'lookAround':s.peek=.93*sin(cycle)*hold;s.tilt=.21*cos(2*cycle)*hold;s.nod=-.13*beat;break;
      case 'shy':s.cover=hold;s.crouch=.5*hold;s.squint=hold;s.ears=.42*hold;break;
      case 'wiggle':s.sway=sin(3*cycle)*hold;s.wag=.61*s.sway;s.lean=.22*s.sway;s.crouch=.42*hold;break;
      case 'dizzy':s.tilt=.52*cos(2*cycle)*hold;s.lean=.24*sin(2*cycle)*hold;
        s.peek=.54*sin(2*cycle)*hold;s.dizzy=hold;s.squint=hold;break;
      case 'shake':s.peek=.62*sin(5*cycle)*hold;s.lean=.17*sin(5*cycle-1)*hold;
        s.ears=.31*sin(5*cycle-.7)*hold;s.wag=.48*sin(5*cycle-2)*hold;break;
      case 'yawn':s.yawn=beat;s.squint=hold;s.nod=-.48*beat;s.sit=hold;break;
    }
    return s;
  }
  window.clipState=(name,u,heading=.5)=>{
    const run=name==='run'?1:name==='walk'?.48:0;
    return pose({t:u*clips[name],phase:u*tau,run,heading,dir:sin(heading)<0?-1:1,
      look:0,tap:0,rest:0,gaze:0,sleep:false},name,u);
  };
  // The inspector is stateless. Each interactive surface has its own action clock.
  window.makePetPlayer=()=>{
    let current='',began=0,wasSleeping=false,previousTap=0,stillSince=0,
        lastAction=0,lastAuto=-10,idleCount=0,preview=false;
    return s=>{
      const now=s.t;
      function play(name){current=name;began=now}
      if(!s.sleep&&wasSleeping&&s.run<.45)play('wake');
      if(s.sleep||s.run>.08)stillSince=now;
      const idle=now-stillSince;
      if(!preview&&(s.sleep||((s.run>.4)&&['sit','yawn','lookAround','sniff','wake'].includes(current))))current='';
      if(!s.sleep&&!current&&idle>1.3&&now-lastAuto>4){
        play(['lookAround','sniff','sit','yawn'][idleCount++%4]);lastAuto=now;
      }
      if(!preview&&s.tap>previousTap+.05&&!s.sleep)play(previousTap>.15?'doubleSwat':'swat');
      previousTap=s.tap;wasSleeping=s.sleep;
      if(s.action&&s.serial!==lastAction){play(s.action);lastAction=s.serial;preview=true}
      const cycles=preview?(current==='run'?4:current==='walk'?2:1):1;
      if(current&&(now-began>=clips[current]*cycles||(preview&&!s.action))){
        current='';preview=false;
      }
      if(current){
        const u=((now-began)/clips[current])%1;
        if(preview){
          const value=window.clipState(current,u,s.heading);
          // Briefly lift out of the parked pose, then settle at the same spot.
          if(current!=='nap')value.rest=s.rest*(1-smooth(min(now-began,clips[current]*cycles-(now-began))/.17));
          value.t=now;
          return value;
        }
        return pose({...s,tap:0},current,u);
      }
      return s;
    };
  };
  function rig(id,s){
    const panda=id==='redpanda',bun=id==='bunny',duck=id==='duck',otter=id==='otter',fox=id==='fox',capy=id==='capybara';
    const [fur,coat,foot]=coats[id],cream=0xfff3d9,dark=0x301c20;
    const {t,phase:p,run:r,turn=0,bank=0,lean=0,sit=0,cover=0,wave=0,fan=0,
      crouch=0,bow=0,lift:air=0,reach=0,curl=0,yawn=0,sway=0}=s;
    const rest=s.rest??(s.sleep?1:0),heading=(s.heading??s.dir*.42)+turn;
    const gallop=smooth((r-.52)/.45);
    const jump=(s.leap||0)*(bun?.72:1);
    const joy=sin(PI*s.tap), breath=sin(3.05*t), kick=sin(p), bounce=cos(p*2);
    const bound=bun?max(0,kick)*10:duck?1.5*bounce:
      -1.75*bounce*(1-gallop)+gallop*(2.7*sin(p-.72)+1.5);
    const bob=bound*r+joy*5+breath*.52-1.5*r, tilt=duck?.18:.045;
    const camera={o:[0,0,0],m:rx(.37)};
    const root=joint(camera,0,(bun?-4:0)+jump,0,mul(rz(bank),ry(heading)));
    const torsoRoll=tilt*r*kick+.018*sin(1.85*t)+lean;
    const body=joint(root,sway*4,-10+bob-6*rest-4*crouch-2*sit,-5-2*sit+3*curl,mul(rz(torsoRoll),rx((bun?.21:.065+.13*gallop)*r*cos(p)-.15*rest-.52*sit+.39*bow)));
    const parts=[];
    function ball(base,x,y,z,a,b,d,col,mat=0,rotation=null,taper=0,curve=0){
      const frame=joint(base,x,y,z,rotation);
      parts.push({frame,size:[a,b,d],col,mat,taper,curve});
      return frame;
    }
    // The paw traces a stance and a lifted return. A segment joins it to the shoulder.
    function limb(parent,start,end,radius,col,mat){
      const [x,y,z]=start,[a,b,d]=end,dx=x-a,dy=y-b,dz=z-d;
      const len=Math.hypot(dx,dy,dz);
      const rot=mul(rz(-Math.atan2(dx,dy)),rx(Math.asin(dz/len)));
      ball(parent,(x+a)/2,(y+b)/2,(z+d)/2,radius,len/2+radius*.76,radius,col,mat,rot);
    }
    const bodyLen=duck?19:bun?15:capy?22:20;
    ball(body,0,0,0,duck?18:16,15.4+breath*.46-3*rest,bodyLen,panda?0xb74923:coat,
      panda?8:capy?0:7,null,.08);
    const tailSwing=(s.wag||0)+.98*curl+sin(t*2.5)*.28+sin(p-.8)*r*.33;
    if(panda||fox||otter){
      // A high plume, a striped brush, or a low tapered swimmer's tail.
      const bend=otter?-1.8:-.76-.46*r+.13*cos(2.3*t)+rest*-.48+.12*kick*r;
      const pivot=joint(body,0,otter?-3:0,-13,mul(ry(.68-.39*r+tailSwing),rx(bend)));
      ball(pivot,0,16,0,otter?6:10.3,21,otter?6:10.3,fox?fur:panda?0xff9238:coat,
        fox?4:panda?5:0,null,otter?.53:fox?.21:-.14,otter?1.6:-4.4+1.4*sin(p-.85)*r);
    }else if(bun)ball(body,0,2,-15,8,7.8,7.6,0xfffaf3);
    else if(duck)ball(body,0,4,-15,8,12,6,fur,0,rx(-.93),.4);
    for(const i of [-1,1]){
      const pawUp=i===1?wave:0,bat=(i===1?s.strike:s.other)||0;
      if(duck){
        ball(body,(15+3*bat)*i,8*pawUp+5*bat+9*cover,-3+14*cover+11*bat,5,9,13,0xffe95a,0,
          mul(rz(i*(.17+joy*.9+.13*kick*r+1.05*pawUp+.48*fan*pawUp+bat+air+lean)),
              rx(bat+.85*cover+.6*reach)));
        const heel=-28+joy*5+max(0,i*kick)*6*r+rest*2+air*5+curl*12+sit*4;
        const step=-i*cos(p)*8*r;
        limb(root,[i*7,-15+bob,-4],[i*8,heel,step-1],2.58,foot,0);
        ball(root,8*i,heel,step+2,6.3,2.9,9,foot,0,mul(ry(.22*i),rx(-.24*i*kick*r)));
        continue;
      }
      for(const front of [-1,1]){
        const f=front===1, axis=bun?front:i*front;
        // A staggered four-beat walk blends into a gathered bound at running speed.
        const stride=p+(axis<0?PI:0)+(f?0:.78);
        const progress=bun?p+(f?0:.82):stride+gallop*((f?0:PI)+i*.35-(axis<0?PI:0)-(f?0:.78));
        const lift=max(0,sin(progress))*r;
        const z0=f?7:-16,hand=f&&i===1?joy:0;
        const z=z0+2-cos(progress)*r*(bun?9:8.75)+hand*12+rest*front*5
          +(f?12*reach+20*bat+8*pawUp+23*cover+5*bow-5*curl:10*sit+9*curl);
        const y=-28+lift*7+joy*5+hand*13+(bun?bound*r*.64:0)+rest*1.2+air*7+curl*14+(f?24*pawUp+14*bat+29*cover:0);
        const x=i*((bun&&!f?11:9)+rest*3+hand*3+(f?pawUp*10+fan*5+bat*3+cover*2:3*sit));
        const paw=bun?fur:capy?0x925936:foot;
        limb(root,[i*9,-11+bob-6*rest,z0],[x,y,z],bun&&!f?7:5.25,
          panda?foot:fox?fur:coat,fox?8:0);
        ball(root,x,y,z+1,5.6,4.65,bun&&!f?9:6.4,paw,0,rx(-.38*r*sin(progress)-hand));
      }
    }
    // Head leads the turn and glances toward the pointer. Ease down onto both paws for a nap.
    const headYaw=(s.peek||0)+(s.gaze||0)+.04*sin(1.7*t)*(1-r);
    const profile=1-cos(heading);
    const pitch=(s.nod||0)+.31*bow+.31*curl-.25+.17*profile+.09*s.look+.035*r*sin(2*p-.44)+rest*.29-joy*.16;
    const roll=(s.tilt||0)+torsoRoll*.47+.052*sin(t*1.85+.3)*(1-r)+.14*joy-.12*rest;
    const head=joint(root,0,(bun?7:9)+bob*.83-15*rest-2*r+breath*.45-9*crouch-12*bow-5*curl+2*sit,11+4*r+4*rest+7*bow-6*sit-3*curl,
      mul(ry(headYaw),mul(rx(pitch),rz(roll))));
    const width=capy?23:bun?22:24, height=duck?21:capy?19:20,depth=capy?22:19;
    ball(head,0,0,0,width,height,depth,fur,panda?1:fox?2:otter?3:0,null,.095);
    for(const i of [-1,1]){
      const flick=(s.ears||0)+.075*sin(t*4.6+i)*Math.pow(max(0,cos(t*1.42+i)),6)+r*.05*sin(p-.6);
      if(fox||panda){
        const ear=joint(head,i*15,13,-1,mul(rz(-i*(.48+flick+rest*.45)),rx(-.19-r*.33)));
        ball(ear,0,3,0,9,fox?14:11,6,panda?cream:fur,0,null,.43);
        ball(ear,0,4.6,3.1,6,fox?9.7:7.6,3.4,panda?0x693435:0x8e392a,0,null,.38);
        ball(ear,0,4.4,5.4,3.65,fox?5.2:4,1.6,0xf99487,0,null,.37);
      }else if(bun){
        const ear=joint(head,10*i,14,-1,mul(rz(-i*(.24+flick+rest*.81)),rx(-.15-.82*r+.25*r*cos(p-.5)+.08*i)));
        ball(ear,0,10,0,6.6,16.7,5,fur);
        ball(ear,0,10,3,3.95,12.8,2.45,0xffa6a2);
      }else if(!duck){
        const ear=ball(head,i*(capy?14:19),capy?15:10,-4,capy?4.7:6,6.6,4.3,coat,0,rz(-i*.46+flick));
        ball(ear,0,.25,2.6,3.35,4.45,2,capy?0x88472d:0x783c30);
      }
    }
    if(capy){
      const fruit=ball(head,-2,24.8,1,8.2,7.1,8,0xff8811,0,rz(.13*kick*r));
      ball(fruit,4,6,0,5.8,1.8,3.5,0x68aa34,0,rz(.45));
    }
    if(duck){
      ball(head,-3,18,0,3.4,7,3.8,fur,0,rz(.64),.24);
      ball(head,2,18,-1,2.6,6,3.2,fur,0,rz(-.23),.27);
    }
    const blink=max(0,1-abs(((t+.15)%4.4)-3.1)*10,1-abs((t%7.7)-6.1)*12);
    const shut=max(s.squint||0,blink,rest,min(1,joy*1.55));
    for(const i of [-1,1]){
      const ex=capy?14:duck?10.4:10.7,ey=capy?1:-1.25;
      const ez=depth*sqrt(1-(ex/width)**2-(ey/height)**2);
      const eye=joint(head,i*ex,ey,ez,ry(i*.41));
      if(shut>.79||capy){
        for(const j of [-1,1])
          ball(eye,j*1.4,0,.57,2.04,1.03,.89,dark,0,rz(j*(joy>.38?-.36:.22)));
      }else{
        const open=1-.88*shut;
        ball(eye,0,0,.15,3.28,4.14*open,2.12,0x24161c,10);
        ball(eye,-.86,1.34*open,2.04,1.1,1.1*open,.56,0xffffff,9);
        ball(eye,1,-.97*open,2.12,.48,.48*open,.33,0xffedd1,9);
      }
      if(!capy){
        const bx=14.38,by=-6.75,bz=depth*sqrt(1-(bx/(width*1.032))**2-(by/height)**2);
        ball(head,i*bx,by,bz,3.89,1.81,.77,panda?0xff967a:0xff9c91,0,mul(ry(i*.56),rx(.27)));
      }
    }
    if(duck){
      ball(head,0,-7.5-joy*1.2-yawn*4,18.8,7.6,2.25,6.4,0xf07118,0,rx(.12+joy*.32));
      ball(head,0,-5.1,19,8.2,2.88,7.4,0xff9822);
      for(const i of [-1,1])ball(head,i*2.6,-3.25,24.1,.56,.5,.86,0x904720);
    }else if(capy){
      const snout=ball(head,0,-7,18,14.8,10.1,8.3,0xab6139);
      for(const i of [-1,1])ball(snout,i*4,2,7.76,1.23,1.75,.88,0x442520);
      ball(snout,0,-4,7.51,4.25,.74+yawn*2.3,.62,dark);
    }else{
      const mz=18.4, size=bun?.78:1;
      if(joy>.25||yawn>.05)ball(head,0,-9-yawn*2,mz+2.7,3.2+yawn,max(joy,yawn)*3.9,1.9,0xdb585a);
      for(const i of [-1,1]){
        ball(head,i*3.31*size,-6.43,mz,5.5*size,4.4*size,4.1*size,bun?0xfff5f0:cream);
        if(otter)for(const j of [-1,1])ball(head,i*(6.12+j*.66),-6.52+j*1.28,21.78,.59,.59,.51,0x713627);
        ball(head,i*1.38,-8.31,mz+3.92*size,1.72,.65,.61,dark,0,rz(i*.24));
      }
      ball(head,0,-4.79+sin(t*13)*(bun?.39:.05),mz+4.04*size,otter?4:bun?2.04:2.95,
        bun?1.61:2.16,1.94,bun?0xf17e7c:dark,10,null,-.28);
    }
    if(s.dizzy)for(let j=0;j<3;j++){
      const a=t*6+j*tau/3;
      ball(head,cos(a)*23,bun?29:26,sin(a)*17,2.55*s.dizzy,2.55*s.dizzy,2.55*s.dizzy,0xffbe22);
    }
    return {head,body,parts};
  }
  const canvas=document.getElementById('stage3d')||document.createElement('canvas');
  canvas.width=canvas.height=320;
  let render;
  function init(){
    try{render=renderer(canvas)}catch(e){console.error(e);render=null}
    window.petRenderer=render?'webgl2':'canvas2d';
  }
  init();
  canvas.addEventListener('webglcontextlost',e=>{e.preventDefault();render=null;window.petRenderer='canvas2d'});
  canvas.addEventListener('webglcontextrestored',init);
  window.drawPet=(ctx,id,state)=>{
    if(!render)return window.drawFlatPet(ctx,id,state);
    render(rig(id,state));
    if(ctx)ctx.drawImage(canvas,-64,-64,128,128);
  };
})();
