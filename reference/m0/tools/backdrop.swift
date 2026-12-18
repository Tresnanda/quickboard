import AppKit
// Neutral full-screen backdrop so transparent panels never show the owner's windows.
// usage: backdrop [hex]   (default d4d4d8)
let hex = CommandLine.arguments.count > 1 ? CommandLine.arguments[1] : "d4d4d8"
var v: UInt64 = 0; Scanner(string: hex).scanHexInt64(&v)
let color = NSColor(srgbRed: CGFloat((v >> 16) & 0xff)/255, green: CGFloat((v >> 8) & 0xff)/255, blue: CGFloat(v & 0xff)/255, alpha: 1)
let app = NSApplication.shared
app.setActivationPolicy(.accessory)
let frame = NSScreen.main!.frame
let w = NSWindow(contentRect: frame, styleMask: [.borderless], backing: .buffered, defer: false)
w.backgroundColor = color
w.level = .normal
w.collectionBehavior = [.canJoinAllSpaces, .stationary]
w.title = "m0-backdrop"
w.orderFrontRegardless()
app.run()
