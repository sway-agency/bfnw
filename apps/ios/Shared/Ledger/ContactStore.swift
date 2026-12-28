import Foundation
import Observation

@MainActor
@Observable
final class ContactStore {
    static let shared = ContactStore()

    nonisolated private static let key = "wallet.contacts"
    private(set) var names: [String: String]

    private init() {
        names = UserDefaults.standard.dictionary(forKey: Self.key) as? [String: String] ?? [:]
    }

    var contacts: [Recipient] {
        names.compactMap { hex, name in Data(hexString: hex).map { Recipient(account: $0, name: name) } }
            .sorted { ($0.name ?? "").localizedCompare($1.name ?? "") == .orderedAscending }
    }

    nonisolated static func name(of account: Data?) -> String? {
        guard let account else { return nil }
        let stored = UserDefaults.standard.dictionary(forKey: Self.key) as? [String: String]
        return stored?[account.hex]
    }

    func save(_ name: String, for account: Data) {
        let trimmed = name.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else { return }
        names[account.hex] = trimmed
        UserDefaults.standard.set(names, forKey: Self.key)
    }
}
