// Negative cases for IX-SW-001: nothing here opts out of Sendable checking.
struct Point: Sendable {
    var x = 0
    var y = 0
}

final class Settings: Sendable {
    let name: String
    init(name: String) { self.name = name }
}

// A comment that mentions @unchecked Sendable is not code.
let note = "@unchecked Sendable"

@MainActor
final class ViewModel {
    var title = ""
}

func submit(_ value: some Sendable) {}
