import Foundation

enum ShortAge {
    private static let minute: Double = 60
    private static let week: Double = 7 * 24 * 3600

    static func text(since date: Date, now: Date = .now) -> String {
        let seconds = max(0, now.timeIntervalSince(date))
        if seconds < minute { return String(localized: "age.now") }
        if seconds >= week { return date.formatted(.dateTime.day().month(.abbreviated)) }
        let units: Set<Duration.UnitsFormatStyle.Unit> = [.days, .hours, .minutes]
        return Duration.seconds(seconds).formatted(.units(allowed: units, width: .abbreviated, maximumUnitCount: 1))
    }
}
