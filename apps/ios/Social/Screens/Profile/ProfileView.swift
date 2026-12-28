import SwiftUI

struct ProfileView: View {
    @Environment(SocialService.self) private var social
    @State private var posts: [FeedPost]?
    @State private var tab = ProfileTab.grid
    @State private var profile: Profile?
    let author: String
    var fallbackName: String?
    var isMine = false

    var body: some View {
        ScrollView {
            VStack(spacing: Spacing.m) {
                ProfileHeader(profile: profile, account: author, fallbackName: name, isMine: isMine)
                ProfileTabs(selection: $tab)
                if isLocked {
                    LockedProfile()
                } else if let posts {
                    ProfilePosts(tab: tab, posts: posts, isMine: isMine)
                } else {
                    SkeletonRows(count: 2).padding(Spacing.m)
                }
            }
        }
        .background(Color.canvas.ignoresSafeArea())
        .navigationTitle(profile.map { "@\($0.username)" } ?? name)
        .navigationBarTitleDisplayMode(.inline)
        .task(id: "\(social.feed.first?.id ?? "")-\(social.followChanges)-\(tab)") { await load() }
        .refreshable { await load() }
        .onChange(of: tab) { posts = nil }
    }

    private func load() async {
        async let loadedPosts = social.posts(by: author, kinds: tab.kinds)
        async let loadedProfile = social.profile(of: author)
        posts = await loadedPosts
        profile = await loadedProfile ?? profile
        if isMine, let profile { social.pendingRequests = profile.pendingRequests }
    }

    private var isLocked: Bool {
        guard let profile, !profile.open, !isMine else { return false }
        return social.followState(of: author, default: profile.followState) != .following
    }

    private var name: String {
        profile?.displayName ?? fallbackName ?? String(localized: "post.unknown")
    }
}
