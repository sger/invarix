// A function that runs isolated to whichever actor is passed in.
actor Inventory {
    var count = 0
}

func restock(_ inventory: isolated Inventory, by amount: Int) {
    inventory.count += amount
}
