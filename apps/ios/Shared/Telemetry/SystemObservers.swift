import Foundation
import UIKit

@MainActor
enum SystemObservers {
    private static var tokens: [NSObjectProtocol] = []

    static func start() {
        UIDevice.current.isBatteryMonitoringEnabled = true
        let observed: [(Notification.Name, String)] = [
            (UIDevice.batteryLevelDidChangeNotification, "battery_change"),
            (UIDevice.batteryStateDidChangeNotification, "battery_state_change"),
            (ProcessInfo.thermalStateDidChangeNotification, "thermal_change"),
            (Notification.Name.NSProcessInfoPowerStateDidChange, "power_mode_change"),
            (UIApplication.didReceiveMemoryWarningNotification, "memory_warning"),
            (UIApplication.protectedDataDidBecomeAvailableNotification, "protected_data_available"),
            (UIApplication.protectedDataWillBecomeUnavailableNotification, "protected_data_unavailable"),
            (UIApplication.significantTimeChangeNotification, "significant_time_change"),
            (UIApplication.backgroundRefreshStatusDidChangeNotification, "background_refresh_change"),
            (.NSSystemTimeZoneDidChange, "time_zone_change"),
        ]
        tokens = observed.map { name, kind in
            NotificationCenter.default.addObserver(forName: name, object: nil, queue: .main) { _ in
                MainActor.assumeIsolated { Telemetry.record(kind) }
            }
        }
    }
}
