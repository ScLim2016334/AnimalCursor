"""Compare raw renderer outputs after accounting for WebGL's bottom-left origin."""
import json
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw
root = Path(__file__).resolve().parents[1]
data = root / "build/qa"
clips = json.loads((data / "clips.json").read_text())
assert clips == json.loads((data / "native.json").read_text())
pets = ['redpanda','bunny','otter','duck','capybara','fox']
sheet = Image.new('RGB',(6*180,4*180+56),'#e0f0e8')
draw = ImageDraw.Draw(sheet)
samples=[]
for col,pet in enumerate(pets):
    def load(ext):
        return np.fromfile(data / (pet+'.'+ext),np.uint8).reshape(len(clips)*3,320,320,4)
    ref = load("webgl")[:,::-1]
    native = load("wgpu")[:,:,:,[2,1,0,3]]
    for index,(a,b) in enumerate(zip(ref,native)):
        mask = (a[:,:,3]>0)|(b[:,:,3]>0)
        assert mask.sum()>3000
        d=np.abs(a[mask].astype(float)-b[mask].astype(float))
        both=(a[:,:,3]==255)&(b[:,:,3]==255)
        intersection=((a[:,:,3]>=128)&(b[:,:,3]>=128)).sum()
        union=((a[:,:,3]>=128)|(b[:,:,3]>=128)).sum()
        samples.append(dict(pet=pet,clip=clips[index//3][0],phase=index%3,
            visible_mae=d.mean(),silhouette_iou=intersection/union,
            interior_rgb_mae=np.abs(a[both,:3].astype(float)-b[both,:3].astype(float)).mean()))
    for pair,index in enumerate([1,(col+2)*3+1]):
        y=pair*388
        draw.text((col*180+12,y+5),pet+' / '+clips[index//3][0],fill='#223636')
        for row,raw in enumerate([ref[index],native[index]]):
            # The GPU supplied premultiplied bytes. Composite once on a known matte.
            matte=raw[:,:,:3]+(1-raw[:,:,3:]/255)*np.array([224,240,232])
            im=Image.fromarray(matte.clip(0,255).astype('uint8')).resize((180,180),Image.Resampling.LANCZOS)
            sheet.paste(im,(col*180,y+20+row*180))
            draw.text((col*180+12,y+21+row*180),['WebGL','Rust'][row],fill='#426b61')
sheet.save(root.parent/'reports/native-comparison.png')
for key in ('visible_mae','interior_rgb_mae','silhouette_iou'):
    v=np.array([s[key] for s in samples])
    print(key,'mean',v.mean(),'range',v.min(),v.max())
print('worst',max(samples,key=lambda s:s['visible_mae']))
(root.parent/'reports/native-frames.json').write_text(json.dumps(samples,indent=1)+'\n')
assert len(samples)==378
assert all(s['silhouette_iou']>.99 and s['visible_mae']<2 for s in samples)
