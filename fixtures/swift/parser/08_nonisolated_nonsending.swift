// An async function that runs on the caller's actor.
struct Formatter {
    nonisolated(nonsending) func render(_ value: Int) async -> String {
        "value: \(value)"
    }
}
