// Work started outside the caller's actor and priority context.
func startIndexing(paths: [String]) {
    Task.detached(priority: .background) {
        for path in paths {
            print("indexing \(path)")
        }
    }
}
