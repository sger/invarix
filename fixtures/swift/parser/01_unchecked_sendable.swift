// A class that promises thread safety the compiler cannot verify.
// The lock guards every access to `hits`, so the author opts out of checking.
import Foundation

final class HitCounter: @unchecked Sendable {
    private let lock = NSLock()
    private var hits = 0

    func record() {
        lock.lock()
        defer { lock.unlock() }
        hits += 1
    }
}
