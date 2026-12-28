import CryptoKit
import Foundation
import Security

enum DeviceKeyError: Error {
    case accessControl
}

enum KeyRole: String, Sendable {
    case wallet
    case validator
    case social

    var keychainAccount: String {
        switch self {
        case .wallet: "device-signing-key"
        case .validator: "validator-signing-key"
        case .social: "social-signing-key"
        }
    }

    var flags: SecAccessControlCreateFlags {
        switch self {
        case .wallet: [.privateKeyUsage, .userPresence]
        case .validator, .social: [.privateKeyUsage]
        }
    }

    var protection: CFString {
        switch self {
        case .wallet: kSecAttrAccessibleWhenUnlockedThisDeviceOnly
        case .validator, .social: kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly
        }
    }
}

struct DeviceKey: Sendable {
    private enum Backing: Sendable {
        case enclave(SecureEnclave.MLDSA65.PrivateKey)
        case software(MLDSA65.PrivateKey)
    }

    private let backing: Backing

    static var hasSecureEnclave: Bool { SecureEnclave.isAvailable }

    var isHardwareBacked: Bool {
        if case .enclave = backing { return true }
        return false
    }

    var publicKey: Data {
        switch backing {
        case .enclave(let key): key.publicKey.rawRepresentation
        case .software(let key): key.publicKey.rawRepresentation
        }
    }

    func sign(_ message: Data) throws -> Data {
        switch backing {
        case .enclave(let key): try key.signature(for: message)
        case .software(let key): try key.signature(for: message)
        }
    }

    static func loadOrCreate(_ role: KeyRole) throws -> DeviceKey {
        guard SecureEnclave.isAvailable else {
            return DeviceKey(backing: .software(try MLDSA65.PrivateKey()))
        }
        if let stored = try load(role) { return stored }
        let key = try SecureEnclave.MLDSA65.PrivateKey(accessControl: try accessControl(for: role))
        do {
            try KeychainStore.save(key.dataRepresentation, account: role.keychainAccount)
        } catch where KeychainStore.isDuplicate(error) {
            if let stored = try load(role) { return stored }
            throw error
        }
        return DeviceKey(backing: .enclave(key))
    }

    private static func load(_ role: KeyRole) throws -> DeviceKey? {
        guard let stored = try KeychainStore.read(account: role.keychainAccount) else { return nil }
        return DeviceKey(backing: .enclave(try SecureEnclave.MLDSA65.PrivateKey(dataRepresentation: stored)))
    }

    private static func accessControl(for role: KeyRole) throws -> SecAccessControl {
        guard let control = SecAccessControlCreateWithFlags(nil, role.protection, role.flags, nil) else {
            throw DeviceKeyError.accessControl
        }
        return control
    }
}
