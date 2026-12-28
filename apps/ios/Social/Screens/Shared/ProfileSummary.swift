import SwiftUI

struct ProfileSummary: View {
    let profile: Profile

    var body: some View {
        if let posts = profile.posts, let followers = profile.followers {
            Text("@\(profile.username)  \(Text("profile.summary \(posts) \(followers)"))")
        } else {
            Text("@\(profile.username)  \u{2026}\(profile.shortAddress)")
        }
    }
}
