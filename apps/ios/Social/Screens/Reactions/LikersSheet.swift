import SwiftUI

struct LikersSheet: View {
    @Environment(SocialService.self) private var social
    @State private var likers: [Profile]?
    let post: FeedPost

    var body: some View {
        NavigationStack {
            ScrollView {
                LazyVStack(alignment: .leading, spacing: 0) {
                    if let likers, likers.isEmpty {
                        EmptyState(title: "likers.empty.title", message: "likers.empty.message")
                            .padding(.top, Spacing.xl)
                    } else if let likers {
                        ForEach(likers, id: \.account) { ProfileRow(profile: $0) }
                    } else {
                        SkeletonRows(count: 3)
                    }
                }
                .padding(.horizontal, Spacing.m)
            }
            .background(Color.canvas.ignoresSafeArea())
            .navigationTitle("likers.title")
            .navigationBarTitleDisplayMode(.inline)
            .socialDestinations()
        }
        .presentationDetents([.medium, .large])
        .task { likers = await social.likers(of: post) }
    }
}
