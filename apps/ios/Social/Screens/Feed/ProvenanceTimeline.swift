import SwiftUI

struct ProvenanceTimeline: View {
    let title: LocalizedStringKey
    let posts: [FeedPost]

    var body: some View {
        if !posts.isEmpty {
            VStack(alignment: .leading, spacing: Spacing.s) {
                Text(title).font(.heading)
                ForEach(posts) { post in
                    HStack(spacing: Spacing.m) {
                        ProfileAvatar(hash: post.authorAvatar, name: post.handle, size: 32)
                        VStack(alignment: .leading, spacing: 2) {
                            Text(post.handle).font(.headline)
                            Text(post.date, format: .dateTime.day().month().hour().minute())
                                .font(.caption)
                                .foregroundStyle(Color.muted)
                        }
                        Spacer()
                        StatusPill(title: post.isInscribed ? "post.signed" : "post.pending", tone: post.isInscribed ? .done : .pending)
                    }
                    .padding(.vertical, Spacing.xs)
                }
            }
        }
    }
}
