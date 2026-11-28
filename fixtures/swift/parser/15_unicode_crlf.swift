// Unicode identifiers, emoji and CRLF line endings. 🌍
struct Χάρτης {
    let όνομα: String
}

func 挨拶(_ 名前: String) -> String {
    "こんにちは、\(名前) 👋"
}

let 🐶 = Χάρτης(όνομα: "σκύλος")
let message = 挨拶(🐶.όνομα)
