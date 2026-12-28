import Foundation

struct Recipient: Hashable, Sendable {
    private static let scheme = "sway:"
    private static let accountLength = 32

    let account: Data
    var name: String?

    var hex: String { account.hex }
    var shareText: String { Self.scheme + account.hex }
    var displayName: String { name ?? account.hex.prefix(6) + "\u{2026}" + account.hex.suffix(6) }

    static func parse(_ text: String) -> Recipient? {
        var cleaned = text.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        if cleaned.hasPrefix(scheme) { cleaned.removeFirst(scheme.count) }
        guard let account = Data(hexString: cleaned), account.count == accountLength else { return nil }
        return Recipient(account: account, name: ContactStore.name(of: account))
    }
}
