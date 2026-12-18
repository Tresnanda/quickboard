import CoreGraphics
import Foundation
let filter = CommandLine.arguments.count > 1 ? CommandLine.arguments[1].lowercased() : ""
let opts: CGWindowListOption = [.optionOnScreenOnly, .excludeDesktopElements]
guard let list = CGWindowListCopyWindowInfo(opts, kCGNullWindowID) as? [[String: Any]] else { exit(1) }
for w in list {
  let owner = (w[kCGWindowOwnerName as String] as? String) ?? ""
  if !filter.isEmpty && !owner.lowercased().contains(filter) { continue }
  let id = w[kCGWindowNumber as String] as? Int ?? 0
  let name = (w[kCGWindowName as String] as? String) ?? ""
  let layer = w[kCGWindowLayer as String] as? Int ?? 0
  let b = w[kCGWindowBounds as String] as? [String: Any] ?? [:]
  let pid = w[kCGWindowOwnerPID as String] as? Int ?? 0
  print("\(id)\t\(pid)\t\(owner)\t\(name)\tlayer=\(layer)\t\(b["X"] ?? 0),\(b["Y"] ?? 0),\(b["Width"] ?? 0),\(b["Height"] ?? 0)")
}
