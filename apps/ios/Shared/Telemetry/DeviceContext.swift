import Darwin
import Foundation
import UIKit
import os

@MainActor
enum DeviceContext {
    static func dynamic() -> [String: JSONValue] {
        let device = UIDevice.current
        device.isBatteryMonitoringEnabled = true
        let app = UIApplication.shared
        let info = ProcessInfo.processInfo
        var context: [String: JSONValue] = [
            "app_state": .string(label(app.applicationState)),
            "battery_level": device.batteryLevel < 0 ? .null : .int(Int64((device.batteryLevel * 100).rounded())),
            "battery_state": .string(label(device.batteryState)),
            "low_power": .bool(info.isLowPowerModeEnabled),
            "thermal": .string(label(info.thermalState)),
            "uptime_ms": .int(Int64(info.systemUptime * 1000)),
            "available_memory": .number(os_proc_available_memory()),
            "active_processors": .number(info.activeProcessorCount),
            "protected_data": .bool(app.isProtectedDataAvailable),
            "background_refresh": .string(label(app.backgroundRefreshStatus)),
            "free_disk": freeDisk(),
            "network": NetworkMonitor.shared.current,
        ]
        context.merge(ResourceUsage.current()) { _, new in new }
        return context
    }

    static func fixed() -> [String: JSONValue] {
        let info = ProcessInfo.processInfo
        let bundle = Bundle.main
        return [
            "model": .string(modelIdentifier()),
            "os_version": .string(info.operatingSystemVersionString),
            "app_version": .optional(bundle.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String),
            "build": .optional(bundle.object(forInfoDictionaryKey: "CFBundleVersion") as? String),
            "processors": .number(info.processorCount),
            "physical_memory": .number(info.physicalMemory),
            "locale": .string(Locale.current.identifier),
            "time_zone": .string(TimeZone.current.identifier),
            "secure_enclave": .bool(DeviceKey.hasSecureEnclave),
        ]
    }

    static func modelIdentifier() -> String {
        var system = utsname()
        uname(&system)
        return withUnsafeBytes(of: &system.machine) { buffer in
            String(decoding: buffer.prefix { $0 != 0 }, as: UTF8.self)
        }
    }

    private static let diskRefresh: Duration = .seconds(60)
    private static var cachedDisk: (value: JSONValue, at: ContinuousClock.Instant)?

    private static func freeDisk() -> JSONValue {
        if let cachedDisk, ContinuousClock.now - cachedDisk.at < diskRefresh { return cachedDisk.value }
        let home = URL(fileURLWithPath: NSHomeDirectory())
        let values = try? home.resourceValues(forKeys: [.volumeAvailableCapacityForImportantUsageKey])
        let value = values?.volumeAvailableCapacityForImportantUsage.map(JSONValue.number) ?? .null
        cachedDisk = (value, .now)
        return value
    }

    private static func label(_ state: UIApplication.State) -> String {
        switch state {
        case .active: "active"
        case .inactive: "inactive"
        case .background: "background"
        @unknown default: "unknown"
        }
    }

    private static func label(_ state: UIDevice.BatteryState) -> String {
        switch state {
        case .charging: "charging"
        case .full: "full"
        case .unplugged: "unplugged"
        default: "unknown"
        }
    }

    static func label(_ state: ProcessInfo.ThermalState) -> String {
        switch state {
        case .nominal: "nominal"
        case .fair: "fair"
        case .serious: "serious"
        case .critical: "critical"
        @unknown default: "unknown"
        }
    }

    private static func label(_ status: UIBackgroundRefreshStatus) -> String {
        switch status {
        case .available: "available"
        case .denied: "denied"
        case .restricted: "restricted"
        @unknown default: "unknown"
        }
    }
}
