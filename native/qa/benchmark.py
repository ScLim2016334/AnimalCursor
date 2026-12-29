"""Run isolated Mac previews with the same injected trace and timing as v0.6."""
from pathlib import Path
import json
import os
import subprocess
import sys
import time
import tempfile

native = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(native.parent / "checks"))
from profile import measure

def inject(source, first, second):
    assert source.count(first)==1, first
    return source.replace(first,second)

def build():
    folder = native / "build/bench"
    folder.mkdir(exist_ok=True,parents=True)
    src=(native/"mac/main.swift").read_text()
    src=inject(src, "    private var lastFrame", r'''    private var mode = "warmup"
    private var began = 0.0
    private var paints = 0
    private func record(_ s: String) {
        FileHandle.standardOutput.write(Data((s+"\n").utf8))
    }
    private var lastFrame''')
    src=inject(src,"        engine = renderer\n        follow()",'''        engine = renderer
        follow()
        began = ProcessInfo.processInfo.systemUptime
        record("ready")
        for (delay,label) in [(3.0,"sleep"),(11.0,"move"),(19.0,"park"),(27.0,"hidden"),(34.0,"done")] {
            DispatchQueue.main.asyncAfter(deadline: .now()+delay) {
                self.record("paints " + self.mode + " " + String(self.paints))
                self.paints = 0
                self.mode = label
                if label == "park" { self.toggleRest() }
                if label == "hidden" { self.togglePause(self.pauseItem) }
                self.record(label)
                if label == "done" { NSApp.terminate(nil) }
            }
        }''')
    src=inject(src,"let mouse = NSEvent.mouseLocation",'''let sampleTime = ProcessInfo.processInfo.systemUptime - began
            let f = NSScreen.main!.visibleFrame
            let a = mode == "move" ? (sampleTime-11)*4.0 : 0
            let mouse = CGPoint(x:f.minX+155+80*cos(a),y:f.minY+165+80*sin(a))''')
    src=inject(src,"pressed: NSEvent.pressedMouseButtons != 0","pressed: false")
    src=inject(src,"if !ac_draw(engine, &frame) { graphicsError() }","if !ac_draw(engine, &frame) { graphicsError() } else { paints += 1 }")
    entry=folder/"main.swift"
    entry.write_text(src)
    subprocess.run(["mac/build.sh"],cwd=native,check=True,env={**os.environ,"MAC_ENTRY":str(entry),"BUILD_DIR":str(folder)})
    return folder/"AnimalCursor Native.app/Contents/MacOS/AnimalCursorNative"

def trial(executable):
    with tempfile.TemporaryFile() as output:
        proc=subprocess.Popen([executable],stdout=output)
        result={}
        def wait(label):
            for _ in range(270):
                lines=os.pread(output.fileno(),65536,0).decode().splitlines()
                if label in lines: return lines
                if proc.poll() is not None: break
                time.sleep(.05)
            raise RuntimeError(lines)
        wait("ready")
        for mode in ("sleep","move","park","hidden"):
            wait(mode)
            time.sleep(3.25 if mode=="sleep" else 2.3)
            result[mode]=measure({proc.pid:"app"},4)
            print(mode,result[mode],flush=True)
        for line in wait("done"):
            if line.startswith("paints "):
                _,key,value=line.split()
                if key in result:result[key]["paints"]=int(value)
        assert proc.wait(timeout=4)==0
        return result

if __name__=="__main__":
    if sys.argv[1:]==["build"]:
        print(build())
    else:
        exe=native/"build/bench/AnimalCursor Native.app/Contents/MacOS/AnimalCursorNative"
        with (native.parent/"reports"/sys.argv[1]).open("x") as log:
            for _ in range(int(sys.argv[2])):
                print(json.dumps(trial(exe)),file=log,flush=True)
