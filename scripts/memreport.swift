// Memory and CPU of an app plus every helper process it is responsible for
// (WebKit WebContent / GPU / Networking). Memory is phys_footprint, the
// number Activity Monitor shows in its Memory column.
//
// usage: memreport <pid> [cpu-seconds]
import Darwin
import Foundation

typealias ResponsibleFn = @convention(c) (pid_t) -> pid_t

guard CommandLine.arguments.count >= 2, let target = pid_t(CommandLine.arguments[1]) else {
    FileHandle.standardError.write("usage: memreport <pid> [cpu-seconds]\n".data(using: .utf8)!)
    exit(2)
}
let cpuSeconds = CommandLine.arguments.count >= 3 ? Double(CommandLine.arguments[2]) ?? 0 : 0

guard let sym = dlsym(dlopen(nil, RTLD_NOW), "responsibility_get_pid_responsible_for_pid") else {
    print("responsibility API not available on this macOS")
    exit(1)
}
let responsible = unsafeBitCast(sym, to: ResponsibleFn.self)

func allPids() -> [pid_t] {
    let n = proc_listallpids(nil, 0)
    var pids = [pid_t](repeating: 0, count: Int(n) + 64)
    let count = pids.withUnsafeMutableBytes { proc_listallpids($0.baseAddress, Int32($0.count)) }
    return Array(pids.prefix(Int(max(count, 0)))).filter { $0 > 0 }
}

func usage(_ pid: pid_t) -> rusage_info_v4? {
    var info = rusage_info_v4()
    let r = withUnsafeMutablePointer(to: &info) { ptr in
        ptr.withMemoryRebound(to: rusage_info_t?.self, capacity: 1) {
            proc_pid_rusage(pid, RUSAGE_INFO_V4, $0)
        }
    }
    return r == 0 ? info : nil
}

func name(_ pid: pid_t) -> String {
    var buf = [CChar](repeating: 0, count: 4096)
    guard proc_pidpath(pid, &buf, UInt32(buf.count)) > 0 else { return "?" }
    return (String(cString: buf) as NSString).lastPathComponent
}

var timebase = mach_timebase_info_data_t()
mach_timebase_info(&timebase)
func cpuNanos(_ u: rusage_info_v4) -> Double {
    Double(u.ri_user_time + u.ri_system_time) * Double(timebase.numer) / Double(timebase.denom)
}

let group = allPids().filter { $0 == target || responsible($0) == target }.sorted()
guard group.contains(target) else {
    print("process \(target) not found")
    exit(1)
}

var before: [pid_t: Double] = [:]
if cpuSeconds > 0 {
    for p in group { if let u = usage(p) { before[p] = cpuNanos(u) } }
    Thread.sleep(forTimeInterval: cpuSeconds)
}

var totalMB = 0.0
var totalCPU = 0.0
func pad(_ s: String, _ n: Int) -> String { s.count >= n ? s : s + String(repeating: " ", count: n - s.count) }
let header = cpuSeconds > 0 ? "   CPU%" : ""
print("    PID  " + pad("PROCESS", 32) + "    MEMORY" + header)
for p in group {
    guard let u = usage(p) else { continue }
    let mb = Double(u.ri_phys_footprint) / 1_048_576
    totalMB += mb
    var line = String(format: "%7d  ", p) + pad(name(p), 32) + String(format: " %6.1f MB", mb)
    if cpuSeconds > 0, let b = before[p] {
        let pct = (cpuNanos(u) - b) / (cpuSeconds * 1e9) * 100
        totalCPU += pct
        line += String(format: "  %5.2f", pct)
    }
    print(line)
}
var total = "         " + pad("TOTAL (\(group.count) processes)", 32) + String(format: " %6.1f MB", totalMB)
if cpuSeconds > 0 { total += String(format: "  %5.2f", totalCPU) }
print(total)
