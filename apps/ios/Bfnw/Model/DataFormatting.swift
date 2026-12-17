import Foundation

extension Data {
    var hex: String {
        map { String(format: "%02x", $0) }.joined()
    }

    var shortHex: String {
        let hex = self.hex
        guard hex.count > 16 else { return hex }
        return "\(hex.prefix(8))\u{2026}\(hex.suffix(8))"
    }
}

enum Clock {
    static var nowMs: Int64 {
        Int64((Date().timeIntervalSince1970 * 1000).rounded())
    }

    static func microseconds(_ duration: Duration) -> Int {
        Int(duration / .microseconds(1))
    }
}
