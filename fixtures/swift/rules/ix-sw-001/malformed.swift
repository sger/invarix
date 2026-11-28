// Malformed: the method and the class are never closed.
// The conformance before the error is still reported, plus IX-SW-000.
final class Counter: @unchecked Sendable {
    private var count = 0

    func increment() {
        count += 1
