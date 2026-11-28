final class Counter: @unchecked Sendable {
    private var count = 0
    func increment() { count += 1 }
}
