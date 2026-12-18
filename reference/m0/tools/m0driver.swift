import Foundation
import CoreGraphics
import ApplicationServices
// M0 input driver: reads "seq command args" lines from a FIFO, posts real HID events, acks "seq" to a file.
// Coordinates are global points, top-left origin (same as CGWindow bounds).
let base = NSString(string: "~/dev/tmp/quickboard-m0").expandingTildeInPath
let fifo = base + "/driver.fifo", ack = base + "/driver.ack"
mkfifo(fifo, 0o600)
let src = CGEventSource(stateID: .hidSystemState)
var btnDown = false
func pos() -> CGPoint { CGEvent(source: nil)?.location ?? .zero }
func mouse(_ t: CGEventType, _ p: CGPoint) { CGEvent(mouseEventSource: src, mouseType: t, mouseCursorPosition: p, mouseButton: .left)?.post(tap: .cghidEventTap) }
func glide(_ to: CGPoint, _ ms: Double) {
  let from = pos(); let steps = max(1, Int(ms / 8))
  for i in 1...steps { let t = Double(i) / Double(steps); let e = t < 0.5 ? 2*t*t : 1 - pow(-2*t+2, 2)/2
    let p = CGPoint(x: from.x + (to.x-from.x)*e, y: from.y + (to.y-from.y)*e)
    mouse(btnDown ? .leftMouseDragged : .mouseMoved, p); usleep(8000) }
}
func flags(_ s: String) -> CGEventFlags { var f = CGEventFlags()
  for m in s.split(separator: ",") { switch m { case "cmd": f.insert(.maskCommand); case "alt": f.insert(.maskAlternate)
    case "shift": f.insert(.maskShift); case "ctrl": f.insert(.maskControl); default: break } }; return f }
func key(_ code: CGKeyCode, _ f: CGEventFlags) {
  let d = CGEvent(keyboardEventSource: src, virtualKey: code, keyDown: true); d?.flags = f; d?.post(tap: .cghidEventTap)
  usleep(30000)
  let u = CGEvent(keyboardEventSource: src, virtualKey: code, keyDown: false); u?.flags = f; u?.post(tap: .cghidEventTap) }
func typeText(_ s: String) { for ch in s.utf16 { var c = ch
  let d = CGEvent(keyboardEventSource: src, virtualKey: 0, keyDown: true); d?.keyboardSetUnicodeString(stringLength: 1, unicodeString: &c); d?.post(tap: .cghidEventTap)
  let u = CGEvent(keyboardEventSource: src, virtualKey: 0, keyDown: false); u?.keyboardSetUnicodeString(stringLength: 1, unicodeString: &c); u?.post(tap: .cghidEventTap)
  usleep(45000) } }
FileManager.default.createFile(atPath: ack, contents: Data("trusted \(AXIsProcessTrusted())\n".utf8))
while true {
  guard let fh = FileHandle(forReadingAtPath: fifo) else { sleep(1); continue }
  let data = fh.readDataToEndOfFile(); fh.closeFile()
  for line in String(decoding: data, as: UTF8.self).split(separator: "\n") {
    var a = line.split(separator: " ", maxSplits: 2).map(String.init)
    guard a.count >= 2 else { continue }
    let seq = a.removeFirst(); let cmd = a.removeFirst(); let rest = a.first ?? ""
    let n = rest.split(separator: " ").compactMap { Double($0) }
    switch cmd {
    case "move": glide(CGPoint(x: n[0], y: n[1]), n.count > 2 ? n[2] : 0)
    case "warp": mouse(.mouseMoved, CGPoint(x: n[0], y: n[1]))
    case "down": btnDown = true; mouse(.leftMouseDown, pos())
    case "up": btnDown = false; mouse(.leftMouseUp, pos())
    case "click": let p = CGPoint(x: n[0], y: n[1]); mouse(.mouseMoved, p); usleep(30000)
      let d = CGEvent(mouseEventSource: src, mouseType: .leftMouseDown, mouseCursorPosition: p, mouseButton: .left)
      d?.setIntegerValueField(.mouseEventClickState, value: n.count > 2 ? Int64(n[2]) : 1); d?.post(tap: .cghidEventTap); usleep(60000)
      let u = CGEvent(mouseEventSource: src, mouseType: .leftMouseUp, mouseCursorPosition: p, mouseButton: .left)
      u?.setIntegerValueField(.mouseEventClickState, value: n.count > 2 ? Int64(n[2]) : 1); u?.post(tap: .cghidEventTap)
    case "rclick": let p = CGPoint(x: n[0], y: n[1])
      CGEvent(mouseEventSource: src, mouseType: .rightMouseDown, mouseCursorPosition: p, mouseButton: .right)?.post(tap: .cghidEventTap); usleep(50000)
      CGEvent(mouseEventSource: src, mouseType: .rightMouseUp, mouseCursorPosition: p, mouseButton: .right)?.post(tap: .cghidEventTap)
    case "key": let p = rest.split(separator: " "); key(CGKeyCode(p[0])!, flags(p.count > 1 ? String(p[1]) : ""))
    case "type": typeText(rest)
    case "scroll": CGEvent(scrollWheelEvent2Source: src, units: .pixel, wheelCount: 1, wheel1: Int32(n[0]), wheel2: 0, wheel3: 0)?.post(tap: .cghidEventTap)
    case "sleep": usleep(useconds_t(n[0] * 1000))
    default: break
    }
    if let h = FileHandle(forWritingAtPath: ack) { h.seekToEndOfFile(); h.write(Data("\(seq)\n".utf8)); h.closeFile() }
  }
}
