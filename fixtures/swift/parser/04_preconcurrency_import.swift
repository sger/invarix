// Importing a module that predates Sendable annotations.
@preconcurrency import LegacyNetworking

func fetchStatus(from client: LegacyClient) -> Int {
    client.statusCode
}
