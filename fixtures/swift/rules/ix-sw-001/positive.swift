// Positive cases for IX-SW-001: each conformance below opts out of Sendable checking.
import Foundation

final class Counter: @unchecked Sendable {
    private var count = 0
    func increment() { count += 1 }
}

struct Box<Value>: @unchecked Sendable {
    var value: Value
}

final class Registry {
    var names: [String] = []
}

extension Registry: @unchecked Sendable {}

final class Session: CustomStringConvertible, @unchecked Swift.Sendable {
    var description: String { "session" }
}

enum Handle: Hashable, @unchecked Sendable {
    case raw(UnsafeRawPointer)
}
