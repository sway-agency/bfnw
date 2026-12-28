import Foundation

enum SwayLink {
    private static let idLength = 64

    static func postId(in text: String) -> String? {
        let trimmed = text.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        let candidate = trimmed.split(whereSeparator: { "/?#".contains($0) }).last.map(String.init) ?? trimmed
        let isHex = candidate.count == idLength && candidate.allSatisfy(\.isHexDigit)
        return isHex ? candidate : nil
    }
}
