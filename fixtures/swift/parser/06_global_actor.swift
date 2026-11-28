// A custom global actor and a type isolated to the main actor.
@globalActor
actor StorageActor {
    static let shared = StorageActor()
}

@MainActor
final class ProgressModel {
    var fraction = 0.0
}

@StorageActor
func flushCache() {}
