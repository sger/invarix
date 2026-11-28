// A dynamic number of child tasks collected through a task group.
func square(_ n: Int) async -> Int { n * n }

func sumOfSquares(upTo limit: Int) async -> Int {
    await withTaskGroup(of: Int.self) { group in
        for n in 1...limit {
            group.addTask { await square(n) }
        }
        var total = 0
        for await value in group {
            total += value
        }
        return total
    }
}
