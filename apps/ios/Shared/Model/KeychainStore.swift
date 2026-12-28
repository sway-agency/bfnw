import Foundation
import Security

enum KeychainError: Error {
    case status(OSStatus)
}

enum KeychainStore {
    private static let service = "app.sway"

    static func read(account: String) throws -> Data? {
        var query = baseQuery(account: account)
        query[kSecReturnData as String] = true
        query[kSecMatchLimit as String] = kSecMatchLimitOne
        var result: CFTypeRef?
        let status = SecItemCopyMatching(query as CFDictionary, &result)
        if status == errSecItemNotFound { return nil }
        guard status == errSecSuccess else { throw KeychainError.status(status) }
        return result as? Data
    }

    private static let sharedGroup = Bundle.main.object(forInfoDictionaryKey: "SwayKeychainGroup") as? String

    static func save(_ data: Data, account: String) throws {
        var query = baseQuery(account: account)
        query[kSecValueData as String] = data
        query[kSecAttrAccessible as String] = kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly
        let status = SecItemAdd(query as CFDictionary, nil)
        guard status == errSecSuccess else { throw KeychainError.status(status) }
    }

    static func write(_ data: Data, account: String) throws {
        let status = SecItemUpdate(baseQuery(account: account) as CFDictionary, [kSecValueData as String: data] as CFDictionary)
        if status == errSecItemNotFound { return try save(data, account: account) }
        guard status == errSecSuccess else { throw KeychainError.status(status) }
    }

    static func isDuplicate(_ error: Error) -> Bool {
        if case KeychainError.status(let status) = error { return status == errSecDuplicateItem }
        return false
    }

    private static func baseQuery(account: String) -> [String: Any] {
        var query: [String: Any] = [
            kSecClass as String: kSecClassGenericPassword,
            kSecAttrService as String: service,
            kSecAttrAccount as String: account,
        ]
        if let sharedGroup, !sharedGroup.isEmpty { query[kSecAttrAccessGroup as String] = sharedGroup }
        return query
    }
}
