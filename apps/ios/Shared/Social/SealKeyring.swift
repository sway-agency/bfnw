import Foundation
import Security

enum SealKeyring {
    private static let seedAccount = "seal-seed"
    private static let circlesAccount = "circle-keys"
    private static let seedLength = 64

    static func keys() throws -> SealKeys {
        if let seed = try KeychainStore.read(account: seedAccount) { return try sealKeys(seed: seed) }
        let seed = try random(seedLength)
        try KeychainStore.write(seed, account: seedAccount)
        return try sealKeys(seed: seed)
    }

    static func circles() -> [UInt64: Data] {
        guard let data = try? KeychainStore.read(account: circlesAccount),
              let stored = try? JSONDecoder().decode([String: Data].self, from: data) else { return [:] }
        return Dictionary(uniqueKeysWithValues: stored.compactMap { key, value in UInt64(key).map { ($0, value) } })
    }

    static func currentCircle() -> (epoch: UInt64, key: Data)? {
        circles().max { $0.key < $1.key }.map { (epoch: $0.key, key: $0.value) }
    }

    static func store(circle: Data, epoch: UInt64) throws {
        var all = circles()
        all[epoch] = circle
        let stored = Dictionary(uniqueKeysWithValues: all.map { (String($0.key), $0.value) })
        try KeychainStore.write(try JSONEncoder().encode(stored), account: circlesAccount)
    }

    static func random(_ count: Int) throws -> Data {
        var bytes = [UInt8](repeating: 0, count: count)
        let status = SecRandomCopyBytes(kSecRandomDefault, count, &bytes)
        guard status == errSecSuccess else { throw KeychainError.status(status) }
        return Data(bytes)
    }
}
