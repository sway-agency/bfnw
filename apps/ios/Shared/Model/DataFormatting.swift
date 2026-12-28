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

extension Data {
    init?(hexString: String) {
        guard hexString.count.isMultiple(of: 2) else { return nil }
        var bytes: [UInt8] = []
        var index = hexString.startIndex
        while index < hexString.endIndex {
            let next = hexString.index(index, offsetBy: 2)
            guard let byte = UInt8(hexString[index..<next], radix: 16) else { return nil }
            bytes.append(byte)
            index = next
        }
        self.init(bytes)
    }
}
