import Foundation

struct NodeIdentity: Sendable {
    let wallet: DeviceKey
    let validator: DeviceKey
    let account: Data
    let deviceId: String

    static func load() throws -> NodeIdentity {
        let wallet = try DeviceKey.loadOrCreate(.wallet)
        let validator = try DeviceKey.loadOrCreate(.validator)
        let account = try accountId(walletKey: wallet.publicKey)
        return NodeIdentity(wallet: wallet, validator: validator, account: account, deviceId: account.hex)
    }
}
