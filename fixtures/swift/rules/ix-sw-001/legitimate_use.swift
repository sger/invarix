// Legitimate use: every access to `entries` is protected by `lock`.
// IX-SW-001 still reports it. A syntax rule cannot verify the locking, so the finding
// stays a Pattern that asks for review; it does not claim a data race.
import Foundation

final class ThumbnailCache: @unchecked Sendable {
    private let lock = NSLock()
    private var entries: [String: Data] = [:]

    func data(for key: String) -> Data? {
        lock.lock()
        defer { lock.unlock() }
        return entries[key]
    }

    func store(_ data: Data, for key: String) {
        lock.lock()
        defer { lock.unlock() }
        entries[key] = data
    }
}
