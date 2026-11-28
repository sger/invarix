// An async function that always switches off the caller's actor.
@concurrent
func checksum(of bytes: [UInt8]) async -> Int {
    bytes.reduce(0) { $0 &+ Int($1) }
}
