import Foundation

struct ActivityEntry: Identifiable, Hashable, Sendable {
    enum Kind: Hashable, Sendable {
        case received, sent, welcome, reward
    }

    enum Status: Hashable, Sendable {
        case pending, settled, rejected
    }

    let id: String
    let kind: Kind
    let counterpart: Data?
    var units: UInt64
    var status: Status
    var height: UInt64?
    var date: Date

    var sign: AmountText.Sign {
        kind == .sent ? .debit : .credit
    }
}
