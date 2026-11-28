// A function that declares the exact error type it can throw.
enum ParseFailure: Error {
    case empty
    case notANumber(String)
}

func parsePort(_ text: String) throws(ParseFailure) -> Int {
    guard !text.isEmpty else { throw .empty }
    guard let port = Int(text) else { throw .notANumber(text) }
    return port
}
