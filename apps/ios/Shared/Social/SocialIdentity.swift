import Foundation

struct SocialIdentity: Sendable {
    private static let tokenAccount = "social-token"

    let key: DeviceKey
    let account: Data

    var hex: String { account.hex }

    static func load() throws -> SocialIdentity {
        let key = try DeviceKey.loadOrCreate(.social)
        return SocialIdentity(key: key, account: try accountId(walletKey: key.publicKey))
    }

    static var storedToken: String? {
        guard let data = try? KeychainStore.read(account: tokenAccount) else { return nil }
        return String(data: data, encoding: .utf8)
    }

    static func store(token: String) throws {
        try KeychainStore.write(Data(token.utf8), account: tokenAccount)
    }

    func sign(_ message: Data) async throws -> String {
        let key = key
        let signature = try await Task.detached(priority: .userInitiated) { try key.sign(message) }.value
        return signature.base64EncodedString()
    }
}
