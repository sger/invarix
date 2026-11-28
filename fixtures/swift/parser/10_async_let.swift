// Two child tasks started together and awaited as a pair.
func loadWidth() async -> Int { 640 }
func loadHeight() async -> Int { 480 }

func loadArea() async -> Int {
    async let width = loadWidth()
    async let height = loadHeight()
    return await width * height
}
