import Foundation

extension Data {
    var shortHex: String {
        let hex = map { String(format: "%02x", $0) }.joined()
        guard hex.count > 16 else { return hex }
        return "\(hex.prefix(8))\u{2026}\(hex.suffix(8))"
    }
}
