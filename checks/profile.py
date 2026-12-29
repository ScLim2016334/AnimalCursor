"""Local macOS CPU time and physical footprint, including the app's WebKit XPC services."""
import ctypes as c, subprocess as sp, sys, time, json, statistics as stats, pathlib
lib=c.CDLL('/usr/lib/libproc.dylib',use_errno=True)
tb=(c.c_uint32*2)()
c.CDLL(None).mach_timebase_info(c.byref(tb))
def group(pid):
    buf=(c.c_uint64*16)()
    assert lib.proc_pidinfo(pid,20,0,buf,c.sizeof(buf))==40, pid
    return buf[0]
def members(pid):
    g=group(pid)
    assert g>1
    out={pid:'app'}
    for line in sp.check_output(['ps','-axo','pid=,comm='],text=True).splitlines():
        p,path=line.strip().split(None,1)
        name=path.split('/')[-1]
        if name in ('com.apple.WebKit.GPU','com.apple.WebKit.WebContent','com.apple.WebKit.Networking'):
            try:
                if group(int(p))==g: out[int(p)]=name.split('.')[-1]
            except AssertionError: pass
    assert len(out)==4,out
    return out
def read(pid):
    b=(c.c_uint64*32)()
    assert lib.proc_pid_rusage(pid,2,c.byref(b))==0,pid
    return ((b[2]+b[3])*tb[0]/tb[1]*1e-9,b[9]/1048576,b[8]/1048576)
def measure(processes,seconds):
    snapshots=[]
    start=time.monotonic()
    for i in range(seconds*4+1):
        time.sleep(max(0,start+i/4-time.monotonic()))
        snapshots.append({k:read(p) for p,k in processes.items()})
    elapsed=time.monotonic()-start
    cpu={k:round(100*(snapshots[-1][k][0]-snapshots[0][k][0])/elapsed,3) for k in processes.values()}
    mem={k:round(stats.mean(s[k][1] for s in snapshots),2) for k in processes.values()}
    return dict(cpu=round(sum(cpu.values()),2),MiB=round(sum(mem.values()),2),seconds=round(elapsed,2),cpuByProcess=cpu,MiBByProcess=mem)
if __name__=='__main__':
    pid=int(sys.argv[1])
    print(json.dumps(dict(pid=pid,group=group(pid),sample=measure(members(pid),int(sys.argv[2])))),flush=True)
