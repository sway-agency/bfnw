import SwiftUI

struct PostGrid: View {
    private static let spacing: CGFloat = 1.5
    private let columns = Array(repeating: GridItem(.flexible(), spacing: spacing), count: 3)

    @State private var reel: ReelSelection?
    let posts: [FeedPost]
    var aspectRatio: CGFloat = 1

    var body: some View {
        LazyVGrid(columns: columns, spacing: Self.spacing) {
            ForEach(posts) { post in
                if post.kind == .video {
                    Button { reel = ReelSelection(start: post, among: posts) } label: {
                        PostTile(post: post, aspectRatio: aspectRatio)
                    }
                    .buttonStyle(.plain)
                } else {
                    NavigationLink(value: PostRoute(post: post)) {
                        PostTile(post: post, aspectRatio: aspectRatio)
                    }
                    .buttonStyle(.plain)
                }
            }
        }
        .fullScreenCover(item: $reel) { ReelViewer(selection: $0) }
    }
}
