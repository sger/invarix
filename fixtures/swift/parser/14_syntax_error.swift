// Deliberately malformed: a stray token and an unclosed brace.
actor Queue {
    var items: [Int] = []

    func push(_ item: Int) {
        items.append(item) )
    }
