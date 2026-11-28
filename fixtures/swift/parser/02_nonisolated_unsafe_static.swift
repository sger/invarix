// A static mutable property explicitly excluded from isolation checking.
enum Settings {
    nonisolated(unsafe) static var verboseLogging = false
}
