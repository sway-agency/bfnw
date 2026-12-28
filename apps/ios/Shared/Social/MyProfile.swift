import Foundation

struct MyProfile: Codable, Equatable, Sendable {
    private static let storageKey = "social.profile"
    private static let usernameMinLength = 3
    private static let usernameMaxLength = 30

    var username: String
    var name: String
    var bio: String
    var avatar: String?
    var isPrivate: Bool

    var trimmedName: String { name.trimmingCharacters(in: .whitespacesAndNewlines) }

    func draft(sealKey: Data) -> ProfileDraft {
        ProfileDraft(
            username: username, sealKey: sealKey,
            face: .open(name: trimmedName, bio: bio, avatar: avatar.flatMap { Data(hexString: $0) })
        )
    }

    static func load(fallbackName: String, wasPrivate: Bool) -> MyProfile {
        if let data = UserDefaults.standard.data(forKey: storageKey),
           let stored = try? JSONDecoder().decode(MyProfile.self, from: data) {
            return stored
        }
        let name = fallbackName.trimmingCharacters(in: .whitespacesAndNewlines)
        return MyProfile(username: username(from: name), name: name, bio: "", avatar: nil, isPrivate: wasPrivate)
    }

    func store() {
        guard let data = try? JSONEncoder().encode(self) else { return }
        UserDefaults.standard.set(data, forKey: Self.storageKey)
    }

    static func username(from name: String) -> String {
        let folded = name.folding(options: [.diacriticInsensitive, .caseInsensitive], locale: .current).lowercased()
        let allowed = folded.map { $0.isLetter || $0.isNumber ? $0 : "_" }
            .filter { $0.isASCII }
        let trimmed = String(allowed).trimmingCharacters(in: CharacterSet(charactersIn: "_"))
        let base = trimmed.isEmpty ? "sway" : trimmed
        let padded = base.count < usernameMinLength ? base + "_sway" : base
        return String(padded.prefix(usernameMaxLength))
    }

    func withSuffix() -> MyProfile {
        var copy = self
        let suffix = "_\(Int.random(in: 1000...9999))"
        copy.username = String(username.prefix(Self.usernameMaxLength - suffix.count)) + suffix
        return copy
    }
}

enum ProfileSaveResult: Equatable {
    case saved, taken, invalid(ProfileIssue), failed
}
