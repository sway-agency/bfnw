import Foundation
import Network

@MainActor
final class NetworkMonitor {
    static let shared = NetworkMonitor()

    private let monitor = NWPathMonitor()
    private(set) var current: JSONValue = .null

    var isOnWiFi: Bool {
        guard case .object(let path) = current, case .array(let interfaces)? = path["interfaces"] else { return false }
        return interfaces.contains(.string("wifi"))
    }

    func start() {
        monitor.pathUpdateHandler = { path in
            let description = Self.describe(path)
            Task { @MainActor in
                NetworkMonitor.shared.current = description
                Telemetry.record("network_change", ["path": description])
            }
        }
        monitor.start(queue: DispatchQueue(label: "app.bfnw.network"))
    }

    private nonisolated static func describe(_ path: NWPath) -> JSONValue {
        let interfaces: [(NWInterface.InterfaceType, String)] = [
            (.wifi, "wifi"), (.cellular, "cellular"), (.wiredEthernet, "ethernet"), (.loopback, "loopback"), (.other, "other"),
        ]
        let active = interfaces.filter { path.usesInterfaceType($0.0) }.map { JSONValue.string($0.1) }
        return .object([
            "status": .string(String(describing: path.status)),
            "interfaces": .array(active),
            "expensive": .bool(path.isExpensive),
            "constrained": .bool(path.isConstrained),
            "ipv4": .bool(path.supportsIPv4),
            "ipv6": .bool(path.supportsIPv6),
            "dns": .bool(path.supportsDNS),
        ])
    }
}
