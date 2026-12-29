// Original AnimalCursor characters. Positions are in local, 120-point illustration space.
(() => {
  const palettes = {
    redpanda:['#ee7740','#bd4a30','#502f30','#fff1d9'],
    fox:['#ff9635','#d96824','#56352b','#fff5dc'],
    bunny:['#fff9f0','#efc6bb','#684643','#ffe1d6'],
    otter:['#aa704b','#734430','#51312a','#ffdfab'],
    duck:['#ffdf58','#f7ac30','#774123','#fff3a0'],
    capybara:['#d9a065','#a86741','#5d392b','#f4c386']
  };
  window.drawFlatPet = (c, id, s) => {
    const {t,phase:p,run:r,tap:h,dir,sleep,look} = s;
    const panda=id==='redpanda', fox=id==='fox', bun=id==='bunny', duck=id==='duck',
          capy=id==='capybara', otter=id==='otter';
    const [fur,shade,ink,cream]=palettes[id], dark='#38252a', light='#fffdf1';
    const {sin,cos,PI}=Math, hop=Math.max(0,sin(p))*r;
    const paint=(fill,line=ink,width=2.15)=>{
      if(fill){ c.fillStyle=fill; c.fill(); }
      if(line){ c.strokeStyle=line; c.lineWidth=width; c.stroke(); }
    };
    const oval=(x,y,a,b,col,line=ink,rot=0,w)=>{
      c.beginPath();c.ellipse(x,y,a,b,rot,0,2*PI);paint(col,line,w);
    };
    const path=(d,col,line=ink,w=2.15)=>{
      const shape=new Path2D(d);
      if(col){c.fillStyle=col;c.fill(shape)}
      if(line){c.strokeStyle=line;c.lineWidth=w;c.stroke(shape)}
    };
    const dot=(x,y,a,b,col,angle=0)=>oval(x,y,a,b,col,null,angle);
    const group=(x,y,angle,fn)=>{
      c.save(); c.translate(x,y);c.rotate(angle);fn();c.restore();
    };
    const breath=sin(t*3.25), sway=sin(t*3+p*.25)*.09, joy=sin(h*PI);
    c.save();c.lineCap='round';c.lineJoin='round';c.scale(dir,1);
    c.translate(0, (bun?9:duck?5:4) + (sleep?11:0) - (bun?14*hop:Math.abs(sin(p))*4*r) - joy*7);
    c.rotate((duck?.13:.04)*r*cos(p)-joy*.055);
    // Tails pivot at the base, independently of the torso.
    group(-13,16, .1+sway+.2*r*sin(p)+(sleep?-.55:0),()=>{
      if(panda||fox){
        const tail=fox?'M3 12 Q-35 19 -39 -25 Q-31 -19 -22 -19 Q-4 -18 3 -2Z':
          'M5 10 C-8 19 -36 9 -40 -11 C-43 -28 -25 -32 -20 -18 Q-17 -7 -4 -7Z';
        path(tail,fur);
        c.save();c.clip(new Path2D(tail));
        if(panda){
          path('M-46 -13 Q-31 -10 -17 -22 M-40 4 Q-25 1 -14 -13 M-22 16 Q-10 5 -8 -9',null,'#913c2f',7);
        } else path('M-48 -30H-17L-18 -13L-24 -14L-24 -8L-30 -9L-34 -2H-45Z',cream,null);
        c.restore();path(tail,null);
      }else if(otter)path('M3 -8 Q-14 7 -32 0 C-47 -3 -35 12 -17 14 Q-5 16 5 9Z',shade);
      else if(bun)oval(-15,1,10,9,light);
      else if(duck)path('M-6 3 Q-23 -7 -25 -2 Q-23 13 -6 15Z',fur);
    });
    const foot=panda||fox?ink:duck?'#ff9a2d':bun?fur:shade;
    for (const i of [-1,1]){
      const k=i*r*cos(p);
      oval(i*13-4+k*(bun?9:6),30+(sleep?-6:0)-Math.max(0,i*sin(p))*r*5,duck||bun?9:7,duck?4:6,foot,ink,k*.4);
    }
    oval(-4,14,duck?25:24,sleep?13:18+breath*.6,panda?'#623538':fur);
    if(!panda&&!capy)dot(3,19,14,11,cream);
    if(duck) {
      group(-12,14,joy-.3*r*cos(p),()=>path('M9 -3 Q-2 -9 -14 -4 Q-11 6 -3 6 Q6 7 9 -3Z','#ffed87',ink,1.8));
    }
    // Head and ears
    group((bun||duck)?4:6,(sleep?6:-7)+1.3*breath+look*3,look*.12+.035*sin(2*t)-joy*.09,()=>{
      for(const i of [-1,1]){
        group(i*(bun?11:18),bun?-16:-13,i*(.25+.05*breath)+r*.2*cos(p)+(sleep?i*.75:0),()=>{
          if(bun){
            c.rotate(-(sleep?0:r*.48));
            oval(0,-11,6.8,17,fur);dot(0,-12,3.5,12,'#ffbaba');
          }else if(fox||panda){
            c.scale(i,1);
            path(fox?'M-11 -3 Q7 -26 9 -16 Q13 -3 9 8Z':'M-11 -3 Q7 -21 10 -12 Q14 -3 7 9Z',panda?cream:fur);
            path('M-6 0 Q6 -13 6 -8 L6 3Z',panda?ink:'#914337',null);
          }else if(!duck){
            oval(0,-4,capy?5:6,6,shade);dot(0,-4,3,3.5,ink);
          }
        });
      }
      if(duck)path('M-8 -19 Q-16 -32 -5 -26 Q-2 -35 4 -23 L5 -17',fur);
      const face=capy?'M-26 0 Q-26 -22 -9 -22 L10 -22 Q24 -22 26 -4 Q34 17 14 20 L-9 20 Q-29 20 -26 0Z':
        'M-27 0 C-25 -15 -18 -22 0 -22 Q24 -22 27 -1 C34 16 16 21 0 21 C-19 21 -34 14 -27 0Z';
      path(face,fur);
      c.save();c.clip(new Path2D(face));
      if(fox||panda){
        path('M-32 2 Q-18 -8 -6 8 Q3 17 12 7 Q23 -5 32 1 V24 H-32Z',cream,null);
        if(panda){
          for (const i of [-1,1]) {
            dot(3+i*14.5,5,7.8,10,'#853736',-.54*i);
            dot(3+i*13,-9,5,2.6,cream,.4*i);
          }
        }
      }else if(otter){
        dot(4,14,24,12,cream);dot(4,7,12,9,cream);
      }else if(capy)dot(10,11,17,12,'#9b5938');
      else if(duck)dot(-11,-14,6,2.4,'#fff3a0',-.4);
      c.restore();path(face,null);
      for(const i of [-1,1]){
        const x=3+i*(capy?15:12), y=capy?-1:2;
        const blink=(t%4.6<.13||t%7.3<.1);
        if(sleep||blink||joy>.42||capy){
          const bend=joy>.42?-4:sleep?3:.5;
          path(`M${x-3.4} ${y} q3.4 ${bend} 6.8 0`,null,dark,2.2);
        }else{
          dot(x,y,2.95,3.85,dark);dot(x+.8,y-1.4,1.05,1.15,'#fff');
        }
        if(!capy||i<0)dot(x+i*4, y+5.7,4.1,2.25,panda?'#f89a84':'#ffad9e');
      }
      if(duck) {
        oval(6,8,8,4.5,'#ff9934',ink,0,1.7);
        path('M-1 8 Q5 10 13 8',null,ink,1.2);
      }else if(capy){
        dot(7,7,1.55,2,dark);dot(14,7,1.55,2,dark);
        path('M5 13 Q10 16 16 13',null,dark,1.65);
        // A tiny yuzu balances on the capybara.
        group(-4,-29,-.14+.14*sin(p)*r,()=>{
          oval(0,0,9,7.7,'#ffa11f',ink,0,1.7);dot(-3,-2,2.3,1.6,'#ffda6e');
          oval(4,-8,5,2.4,'#88b754',ink,-.55,1.45);
        });
      }else{
        if(panda||fox)dot(3,8,9,6,cream);
        if(joy>.42)oval(3,10,3.1,3.3,'#ed8075',dark,0,1.45);
        else path('M-2 9 Q0 12 3 9 Q6 12 8 9',null,dark,1.65);
        path('M0 5 Q3 3 6 5 Q3 10 0 5Z',bun?'#d67878':dark,bun?'#ae5b58':dark,1);
        if(otter)for(const i of [-1,1])for(const j of [-1,1]) dot(3+i*(7+j),7+j*1.5,.8,.8,ink);
      }
    });
    if(!duck){
      for(const i of [-1,1]){
        const lift=joy*(i===1?12:4)+r*sin(p)*i*3;
        oval(4+i*12+i*joy*4,20-lift,5.3,7.2,foot,ink,i*(.48-joy*1.55)+cos(p)*r*.45,1.9);
      }
    }
    c.restore();
  };
})();
