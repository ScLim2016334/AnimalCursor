(() => {
  'use strict';
  const el=q=>document.querySelector(q);
  const world=el('#world'), c=world.getContext('2d'), nav=el('nav'), hint=el('#hint');
  const bg=document.createElement('canvas'), b=bg.getContext('2d');
  const species={redpanda:'Red panda',bunny:'Bunny',otter:'Otter',duck:'Duck',capybara:'Capybara',fox:'Fox'};
  const snacks=['🍎','🥕','🐟','🌽','🍊','🍓'];
  const {PI,sin,cos,min,max,exp,hypot}=Math;
  const clamp=(x,lo,hi)=>max(lo,min(hi,x));
  let w,H,floor,scale,dpr,x,y,mx,my,started=false,paused=false,t=0,last=0,
    lastMove=0,phase=0,run=0,tap=0,turn=0,dir=1,index=0,food=null,hearts=[],dust=[];
  const trail=[];
  let length=0,speed=0,heading=.43,gaze=0,look=0,rest=0,bearing=.43;
  const angle=a=>Math.atan2(sin(a),cos(a));
  // Queue screen positions, not just the most recent target. The unconsumed
  // polyline includes the gap behind the pointer, even as it rounds a corner.
  function record(px,py){
    const padding=min(40*scale,w/2,floor/2);
    const tx=clamp(px,padding,w-padding),ty=clamp(py,padding,floor-padding);
    const end=trail.at(-1),d=hypot(tx-(end?.x??x),ty-(end?.y??y));
    if(d<.6)return;
    length+=d;
    trail.push({x:tx,y:ty});
  }
  function advance(dt){
    const gap=started?43*scale:0;
    const ahead=food?food.remaining:max(0,length-gap);
    // Ease into a trot, catch up after a long flick, brake into the final steps.
    const target=min(ahead*9,700*scale+ahead*2);
    speed+=(target-speed)*(1-exp(-dt*(target>speed?12:24)));
    let budget=min(ahead,speed*dt);
    if(ahead<.15)budget=ahead;
    const moved=budget,oldX=x,oldY=y;
    while(budget>0&&trail.length){
      const dx=trail[0].x-x,dy=trail[0].y-y,d=hypot(dx,dy);
      if(d>budget){
        x+=dx*budget/d;y+=dy*budget/d;break;
      }
      x=trail[0].x;y=trail[0].y;trail.shift();budget-=d;
    }
    length=trail.length?max(0,length-moved):0;
    if(food)food.remaining=max(0,food.remaining-moved);
    // Read a few points ahead of the feet so the head leads around a bend.
    if(moved>.05){
      let nose={x,y},reach=8*scale;
      for(const point of trail){
        const dx=point.x-nose.x,dy=point.y-nose.y,d=hypot(dx,dy);
        if(d>reach){nose={x:nose.x+dx*reach/d,y:nose.y+dy*reach/d};break}
        nose=point;reach-=d;
      }
      if(hypot(nose.x-oldX,nose.y-oldY)>1)bearing=Math.atan2(nose.x-oldX,nose.y-oldY);
      if(Math.abs(sin(bearing))>.15)dir=Math.sign(sin(bearing));
    }
    const idle=t-lastMove,settled=(!started||idle>.85)&&run<.09&&!food;
    const desired=settled?dir*.43:bearing;
    heading=angle(heading+angle(desired-heading)*(1-exp(-dt*(settled?3.7:14))));
    const dx=(food?.x??mx)-x,dy=(food?.y??my)-y;
    const face=settled||hypot(dx,dy)<3?0:clamp(angle(Math.atan2(dx,dy)-heading),-.58,.58);
    gaze+=(face-gaze)*(1-exp(-dt*13));
    look+=((settled?0:clamp(dy/(65*scale),-1,1))-look)*(1-exp(-dt*10));
    rest+=((settled&&idle>5?1:0)-rest)*(1-exp(-dt*(idle>5?4:12)));
    run+=(min(1,moved/max(.001,dt*scale*195))-run)*(1-exp(-dt*15));
    phase+=min(22*dt,moved*2*PI/(58*scale));
  }
  const oval=(g,x,y,a,b,color,r=0)=>{
    g.beginPath();g.ellipse(x,y,a,b,r,0,2*PI);g.fillStyle=color;g.fill();
  };
  function landscape(){
    let seed=572;
    const rand=()=>((seed=seed*16807%2147483647)/2147483647);
    const sky=b.createLinearGradient(0,0,0,H*.6);
    sky.addColorStop(0,'#a9dfed');sky.addColorStop(1,'#fff4cb');
    b.fillStyle=sky;b.fillRect(0,0,w,H);
    const k=clamp(w/1100,.53,1.45);
    b.save();b.translate((w<720?.85:.809)*w,(w<720?.346:.249)*H);b.scale(k,k);
    for(let i=0;i<12;i++){b.rotate(PI/6);oval(b,0,-56,3.1,7.5,'#ffcc61')}
    oval(b,0,0,42,42,'#ffda71');
    for(const sign of [-1,1]){
      oval(b,sign*11,0,2.45,3.6,'#784d34');oval(b,sign*18,6,5.5,3,'#ffac67');
    }
    b.beginPath();b.arc(0,2,4,0,PI);b.strokeStyle='#784d34';b.lineWidth=2.2;b.stroke();b.restore();
    function cloud(x,y,s){
      b.save();b.translate(w*x,H*y);b.scale(k*s,k*s);b.fillStyle='#fffdf0';
      b.fill(new Path2D('M-104 15 Q-112 -5 -72 -7 Q-57 -47 -22 -29 C4 -88 69 -52 63 -20 Q111 -19 109 13 Q108 27 9 27 Q-100 28 -104 15'));b.restore();
    }
    cloud(.092,.29,.93);cloud(.22,.325,.43);cloud(.942,w<720?.407:.307,.86);cloud(.68,.132,.33);cloud(.31,.15,.22);
    function ridge(y,amp,off,color,trees){
      const line=x=>H*(y+amp*sin(x/w*5.8+off)+.024*cos(x/w*10+off));
      b.beginPath();b.moveTo(-1,H);
      for(let x=-1;x<w+9;x+=6)b.lineTo(x,line(x));
      b.lineTo(w+9,H);b.fillStyle=color;b.fill();
      for(let i=0;i<trees;i++){
        const a=w*rand(),z=k*(7+rand()*15);oval(b,a,line(a)+2,z,1.25*z,color);
      }
    }
    ridge(.493,.073,3.7,'#a5d8bb',56);
    ridge(.565,.091,1.3,'#89c8a4',62);
    ridge(.593,.082,4.8,'#c0df91',0);
    function tree(px,py,s){
      b.save();b.translate(px*w,py*H);b.scale(k*s,k*s);
      oval(b,0,0,45,7,'#78b28588');
      oval(b,0,-39,6,42,'#a67a50');
      oval(b,0,-98,44,70,'#62b48a');oval(b,-7,-109,37,58,'#78c995');
      for(let i=0;i<10;i++)oval(b,rand()*47-31,rand()*-77-65,3,6,'#b1e4a5',.65);
      b.restore();
    }
    tree(.055,.54,.86);tree(.112,.55,.58);tree(.925,.565,1);tree(.994,.556,.62);
    ridge(.63,.035,2,'#a5d781',0);
    const meadow=b.createLinearGradient(0,H*.61,0,H);
    meadow.addColorStop(0,'#b4e092');meadow.addColorStop(1,'#85c87c');
    ridge(.68,.036,-1.5,meadow,0);
    for(let i=0;i<w*.18;i++){
      const x=rand()*w,y=H*(.63+rand()*.38),s=(.45+rand())*k*(y/H);
      if(i%3){
        oval(b,x,y,6*s,2.4*s,'#eaf2ac88');
        oval(b,x+10*s,y,2*s,1.5*s,'#eaf2ac88');
      }else{
        for(const j of [-1,1])oval(b,x+j*3*s,y,2*s,5*s,'#69b679a0',j*.63);
      }
    }
    function flower(x,y,s,col){
      b.save();b.translate(x,y);b.scale(s,s);
      oval(b,0,8,1.7,9,'#59a96c');oval(b,4,11,2.6,6,'#59a96c',.91);
      for(let l=0;l<5;l++){b.rotate(2*PI/5);oval(b,0,-4.5,3.6,4.5,col)}
      oval(b,0,0,3.7,3.7,'#ffb33a');b.restore();
    }
    for(let i=0;i<40;i++){
      const y=.645+rand()*.36;
      const x=(i%2?1:-1)*(.23+rand()*.27)+.5;
      flower(x*w,y*H,k*(.57+(y-.65)*2)*(.65+rand()*.62),['#fffef0','#fff5ad','#ffb1a6','#fffef0'][i%4]);
    }
  }
  function resize(){
    dpr=min(2,devicePixelRatio||1);w=world.clientWidth;H=world.clientHeight;
    for(const ctx of [c,b]){
      ctx.canvas.width=Math.round(w*dpr);ctx.canvas.height=Math.round(H*dpr);
      ctx.setTransform(dpr,0,0,dpr,0,0);
    }
    floor=nav.getBoundingClientRect().top-6;
    scale=clamp(min(w/310,H/392),.78,2.5);
    landscape();
    if(!started){x=mx=w/2;y=my=floor*.69}
    else{x=clamp(x,50,w-50);y=clamp(y,50,floor-40);mx=x;my=y;food=null}
    trail.length=0;length=speed=run=0;
    paint();
  }
  const pets=Object.keys(species), player=makePetPlayer();
  function choose(i){
    index=i;food=null;turn=0;tap=1;lastMove=t;
    [...nav.children].forEach((btn,j)=>btn.setAttribute('aria-pressed',String(i===j)));
    if(paused)togglePause();
  }
  pets.forEach((id,i)=>{
    const btn=document.createElement('button'), icon=document.createElement('canvas');
    icon.width=icon.height=200;
    const g=icon.getContext('2d');g.translate(99,99);g.scale(1.94,1.94);
    drawPet(g,id,{t:1,phase:0,dir:1,run:0,tap:0,sleep:false,look:0,heading:.43,gaze:0,rest:0});
    btn.append(icon,species[id]);btn.onclick=()=>choose(i);nav.append(btn);
  });
  function follow(e){
    if(paused)return;
    started=true;hint.style.opacity=0;
    for(const sample of e.getCoalescedEvents?.()??[])record(sample.clientX,sample.clientY);
    mx=e.clientX;my=e.clientY;lastMove=t;
    record(mx,my);
  }
  world.onpointermove=follow;
  world.onpointerdown=e=>{
    if(paused||e.button!==0)return;
    follow(e);world.setPointerCapture(e.pointerId);
    food={x:clamp(mx,22,w-22),y:clamp(my,28,floor-12),born:t,remaining:length};
  };

  world.onwheel=e=>{if(!paused){follow(e);if(turn<=0)turn=1}};
  function togglePause(){
    paused=!paused;
    const button=el('#pause');
    button.setAttribute('aria-label',button.title=paused?'Resume':'Pause');
    button.querySelector('path').setAttribute('d',paused?'M5 2L18 10L5 18Z':'M4 3h4v14H4zm8 0h4v14h-4z');
    hint.style.opacity=paused||!started?1:0;
    hint.innerHTML=paused?'Taking a break<small>Press play to resume</small>':'Meet your little shadow<small>Move to explore · Tap to feed</small>';
  }
  el('#pause').onclick=togglePause;
  const help=el('#help'),guide=el('#guide');
  function showHelp(show){help.hidden=!show;guide.setAttribute('aria-expanded',String(show))}
  guide.onclick=()=>showHelp(help.hidden);help.querySelector('button').onclick=()=>showHelp(false);
  world.addEventListener('pointerdown',()=>showHelp(false));
  window.onkeydown=e=>{
    if(e.key==='Escape')showHelp(false);
    if(e.code==='Space' && (e.target.tagName!=='BUTTON'||nav.contains(e.target))){e.preventDefault();if(!e.repeat)togglePause()}
    if(/^[1-6]$/.test(e.key))choose(Number(e.key)-1);
  };
  function step(dt){
    t+=dt;tap=max(0,tap-dt*1.72);turn=max(0,turn-dt*1.68);
    advance(dt);
    if(run>.66&&(!dust.length||t-dust[dust.length-1].t>.065))dust.push({x:x-sin(heading)*18*scale,y:y+(27-cos(heading)*12)*scale,t});
    if(food&&food.remaining<scale*12){
      tap=1;lastMove=t;food=null;
      for(let i=0;i<4;i++)hearts.push({x:x+(i-1.5)*14*scale,y:y-20*scale,t:t+i*.05});
    }
    hearts=hearts.filter(m=>t-m.t<.96);dust=dust.filter(m=>t-m.t<.37);
  }
  function paint(){
    c.drawImage(bg,0,0,w,H);
    const sleep=rest>.55;
    for(const m of dust){const f=(t-m.t)/.37;oval(c,m.x,m.y-12*f,scale*7*(1-f),scale*5*(1-f),'#fff8ce99')}
    if(food){
      c.font=scale*22+'px system-ui';c.textAlign='center';
      c.fillText(snacks[index],food.x,food.y+6-6*Math.abs(sin((t-food.born)*6)));
    }
    c.save();c.translate(x,y);c.scale(scale,scale);
    oval(c,0,39,31,5,'#396c5030');
    c.save();

    const state=player({t:t+.5,phase,dir,run,sleep,tap,look,heading,gaze,rest});
    drawPet(c,pets[index],turn>0?clipState('roll',1-turn,heading):state);
    c.restore();
    if(sleep){
      c.fillStyle='#55433b';c.textAlign='center';
      for(let i=0;i<3;i++){c.font='bold '+(8+i*2)+'px system-ui';c.fillText('z',dir*(30+i*6),-13-i*9+2*sin(t*3+i))}
    }
    c.restore();
    for(const m of hearts){
      const f=t-m.t;if(f<0)continue;
      const a=scale*min(1,f*9)*(1-f)*.86;
      c.save();c.translate(m.x+sin(f*8)*5,m.y-58*f*scale);c.scale(a,a);c.fillStyle='#fa797b';c.strokeStyle='#fff7dc';c.lineWidth=1.6;
      const heart=new Path2D('M0 7 C-19 -5 -5 -13 0 -6 C6 -13 18 -5 0 7Z');c.fill(heart);c.stroke(heart);c.restore();
    }
  }
  function frame(now){
    const dt=min(.05,(now-last)/1000);last=now;
    if(!paused){step(dt);paint()}
    requestAnimationFrame(frame);
  }
  choose(0);tap=0;window.addEventListener('resize',resize);resize();requestAnimationFrame(frame);
})();
