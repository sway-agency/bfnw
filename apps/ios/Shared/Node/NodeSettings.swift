import Foundation

struct NodeSettings: Equatable, Sendable {
    private static let serverKey = "settings.server"
    private static let networkKeyKey = "settings.networkKey"
    private static let nameKey = "settings.name"
    private static let participatesKey = "settings.participates"
    private static let sharedNameAccount = "profile-name"
    private static let defaultPort = 8080

    var serverURL: String
    var networkKey: String
    var deviceName: String
    var participates: Bool

    var isComplete: Bool {
        server != nil && !deviceName.trimmingCharacters(in: .whitespaces).isEmpty
    }

    var server: URL? {
        let trimmed = serverURL.trimmingCharacters(in: .whitespacesAndNewlines)
        let withScheme = trimmed.contains("://") ? trimmed : "https://\(trimmed)"
        guard var components = URLComponents(string: withScheme), components.host?.isEmpty == false else { return nil }
        components.scheme = "https"
        if components.port == nil { components.port = Self.defaultPort }
        return components.url
    }

    static func load() -> NodeSettings {
        let defaults = UserDefaults.standard
        return NodeSettings(
            serverURL: defaults.string(forKey: serverKey) ?? bundledServer,
            networkKey: defaults.string(forKey: networkKeyKey) ?? bundled("SwayNetworkKey"),
            deviceName: sharedName ?? defaults.string(forKey: nameKey) ?? "",
            participates: defaults.object(forKey: participatesKey) as? Bool ?? bundledParticipation
        )
    }

    func save() {
        let defaults = UserDefaults.standard
        defaults.set(serverURL, forKey: Self.serverKey)
        defaults.set(networkKey, forKey: Self.networkKeyKey)
        defaults.set(deviceName, forKey: Self.nameKey)
        defaults.set(participates, forKey: Self.participatesKey)
        try? KeychainStore.write(Data(deviceName.utf8), account: Self.sharedNameAccount)
    }

    private static var sharedName: String? {
        guard let data = try? KeychainStore.read(account: sharedNameAccount) else { return nil }
        return String(data: data, encoding: .utf8).flatMap { $0.isEmpty ? nil : $0 }
    }

    private static var bundledParticipation: Bool {
        Bundle.main.object(forInfoDictionaryKey: "SwayAttestsByDefault") as? Bool ?? false
    }

    private static var bundledServer: String {
        let host = bundled("SwayNetworkHost")
        guard !host.isEmpty else { return "" }
        return "\(bundled("SwayNetworkScheme"))://\(host)"
    }

    private static func bundled(_ key: String) -> String {
        Bundle.main.object(forInfoDictionaryKey: key) as? String ?? ""
    }
}
