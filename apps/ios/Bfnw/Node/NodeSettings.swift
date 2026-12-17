import Foundation

struct NodeSettings: Equatable, Sendable {
    private static let serverKey = "settings.server"
    private static let networkKeyKey = "settings.networkKey"
    private static let nameKey = "settings.name"

    var serverURL: String
    var networkKey: String
    var deviceName: String

    var isComplete: Bool {
        URL(string: serverURL)?.host() != nil && !deviceName.isEmpty
    }

    static func load() -> NodeSettings {
        let defaults = UserDefaults.standard
        return NodeSettings(
            serverURL: defaults.string(forKey: serverKey) ?? "",
            networkKey: defaults.string(forKey: networkKeyKey) ?? "",
            deviceName: defaults.string(forKey: nameKey) ?? ""
        )
    }

    func save() {
        let defaults = UserDefaults.standard
        defaults.set(serverURL, forKey: Self.serverKey)
        defaults.set(networkKey, forKey: Self.networkKeyKey)
        defaults.set(deviceName, forKey: Self.nameKey)
    }
}
