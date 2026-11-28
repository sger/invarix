// Bridging a completion-handler API into async/await.
func legacyLookup(_ key: String, completion: @escaping (String?) -> Void) {
    completion(key.isEmpty ? nil : key.uppercased())
}

func lookup(_ key: String) async -> String? {
    await withCheckedContinuation { continuation in
        legacyLookup(key) { result in
            continuation.resume(returning: result)
        }
    }
}
