import CryptoKit
import Foundation
import LocalAuthentication
import Security

enum DeviceKeyError: Error {
    case accessControl
}

struct DeviceKey: Sendable {
    private enum Backing: Sendable {
        case enclave(SecureEnclave.MLDSA65.PrivateKey)
        case software(MLDSA65.PrivateKey)
    }

    private static let keychainAccount = "device-signing-key"
    private let backing: Backing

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

    static func loadOrCreate() throws -> DeviceKey {
        guard SecureEnclave.isAvailable else {
            return DeviceKey(backing: .software(try MLDSA65.PrivateKey()))
        }
        if let stored = try KeychainStore.read(account: keychainAccount) {
            let key = try SecureEnclave.MLDSA65.PrivateKey(dataRepresentation: stored)
            return DeviceKey(backing: .enclave(key))
        }
        let key = try SecureEnclave.MLDSA65.PrivateKey(accessControl: try userPresenceControl())
        try KeychainStore.save(key.dataRepresentation, account: keychainAccount)
        return DeviceKey(backing: .enclave(key))
    }

    private static func userPresenceControl() throws -> SecAccessControl {
        let flags: SecAccessControlCreateFlags = [.privateKeyUsage, .userPresence]
        guard let control = SecAccessControlCreateWithFlags(
            nil, kSecAttrAccessibleWhenUnlockedThisDeviceOnly, flags, nil
        ) else {
            throw DeviceKeyError.accessControl
        }
        return control
    }
}
