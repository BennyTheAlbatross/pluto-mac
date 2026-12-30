import AppKit

guard let app = NSWorkspace.shared.frontmostApplication else {
    exit(1)
}
exit(app.terminate() ? 0 : 1)
