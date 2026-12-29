// Extract the original WebGL frames directly. No canvas colour conversion or screenshots.
const {chromium}=require('playwright'),fs=require('node:fs'),path=require('node:path');
const {pathToFileURL}=require('node:url');
(async()=>{
 const browser=await chromium.launch({executablePath:process.env.CHROME,headless:true,args:['--enable-unsafe-swiftshader']});
 const dir=path.resolve(__dirname,'../build/qa');
 fs.mkdirSync(dir,{recursive:true});
 try{
    const page=await browser.newPage();
    await page.goto(pathToFileURL(path.resolve(__dirname,'../../sprites.html')).href);
    await page.evaluate(()=>{window.refCanvas=document.createElement('canvas');
        // Load the same rig separately so the inspector's timeline cannot change it.
        refCanvas.id='stage3d';document.body.prepend(refCanvas);});
    await page.addScriptTag({path:path.resolve(__dirname,'../../pets.js')});
    const manifest=await page.evaluate(()=>Object.entries(petClips));
    fs.writeFileSync(path.join(dir,'clips.json'),JSON.stringify(manifest));
    for(const pet of ['redpanda','bunny','otter','duck','capybara','fox']){
        const out=fs.openSync(path.join(dir,pet+'.webgl'),'w');
        for(const [name] of manifest){
            const frames=await page.evaluate(({pet,name})=>{
                const g=refCanvas.getContext('webgl2');
                if(!g||petRenderer!=='webgl2')throw Error('No WebGL 2');
                return [[.16,-1.2],[.4,.54],[.71,2.65]].map(([u,heading])=>{
                    drawPet(null,pet,clipState(name,u,heading));
                    const bytes=new Uint8Array(320*320*4);
                    g.readPixels(0,0,320,320,g.RGBA,g.UNSIGNED_BYTE,bytes);
                    let raw='';
                    for(let j=0;j<bytes.length;j+=8192)raw+=String.fromCharCode(...bytes.subarray(j,j+8192));
                    return btoa(raw);
                });
            },{pet,name});
            for (const data of frames) fs.writeSync(out,Buffer.from(data,'base64'));
        }
        fs.closeSync(out);console.log('Reference complete',pet);
    }
 }finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
