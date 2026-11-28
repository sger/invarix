// Values transferred into and out of a function across isolation regions.
final class Envelope {
    var payload: [UInt8] = []
}

func reseal(_ envelope: sending Envelope) -> sending Envelope {
    envelope.payload.append(0)
    return envelope
}
