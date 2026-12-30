// Encode the renderer's own premultiplied BGRA buffers, preserving alpha.
import Foundation
import CoreGraphics
import ImageIO

let root = URL(fileURLWithPath: FileManager.default.currentDirectoryPath)
let output = root.appendingPathComponent("mac/portraits")
let frames = root.appendingPathComponent("build/roster")
try FileManager.default.createDirectory(at: output, withIntermediateDirectories:true)
let pets = try JSONDecoder().decode([[String]].self, from: Data(contentsOf:frames.appendingPathComponent("pets.json")))
let space = CGColorSpace(name:CGColorSpace.sRGB)!
let flags = CGBitmapInfo.byteOrder32Little.rawValue | CGImageAlphaInfo.premultipliedFirst.rawValue
func image(_ name:String) throws -> CGImage {
    let data=try Data(contentsOf:frames.appendingPathComponent(name+".bgra"))
    let provider=CGDataProvider(data:data as CFData)!
    return CGImage(width:320,height:320,bitsPerComponent:8,bitsPerPixel:32,bytesPerRow:1280,space:space,bitmapInfo:CGBitmapInfo(rawValue:flags),provider:provider,decode:nil,shouldInterpolate:true,intent:.defaultIntent)!
}
func save(_ image:CGImage,_ file:URL) {
    let writer=CGImageDestinationCreateWithURL(file as CFURL,"public.png" as CFString,1,nil)!
    CGImageDestinationAddImage(writer,image,nil)
    precondition(CGImageDestinationFinalize(writer))
}
func context(_ w:Int,_ h:Int)->CGContext {
    let c=CGContext(data:nil,width:w,height:h,bitsPerComponent:8,bytesPerRow:4*w,space:space,bitmapInfo:flags)!
    c.interpolationQuality = .high
    return c
}
for pet in pets {
    let c=context(192,192)
    try c.draw(image(pet[0]+"-idle-2"),in: CGRect(x:0,y:0,width:192,height:192))
    save(c.makeImage()!,output.appendingPathComponent(pet[0]+".png"))
}
let columns=["idle-2","run-4","wave-2","nap-2","idle-5"]
let rows = pets.dropFirst(6)
let c=context(columns.count*145,rows.count*140)
c.setFillColor(red:0.81,green:0.92,blue:0.915,alpha:1)
c.fill(CGRect(x:0,y:0,width:c.width,height:c.height))
for (row,pet) in rows.enumerated(){
    for (col,key) in columns.enumerated(){
        try c.draw(image(pet[0]+"-"+key),in:CGRect(x:145*col-24,y:(rows.count-1-row)*140-26,width:192,height:192))
    }
}
save(c.makeImage()!,root.deletingLastPathComponent().appendingPathComponent("reports/roster-v081.png"))
