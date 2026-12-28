import SwiftUI

struct PostContentView: View {
    @Environment(SocialService.self) private var social
    @State private var reel: ReelSelection?
    @State private var burst = 0
    let post: FeedPost

    var body: some View {
        Group {
            if post.isVideo {
                AutoplayVideo(post: post)
                    .aspectRatio(4 / 5, contentMode: .fit)
                    .clipped()
            } else if let media = post.media {
                RemoteImage(hash: media)
                    .accessibilityLabel(Text("post.photo \(post.handle)"))
            }
        }
        .frame(maxWidth: .infinity)
        .overlay { HeartBurst(trigger: burst) }
        .contentShape(Rectangle())
        .onTapGesture(count: 2) { doubleTap() }
        .onTapGesture { if post.kind == .video { reel = ReelSelection(start: post, among: nearby) } }
        .fullScreenCover(item: $reel) { ReelViewer(selection: $0) }
    }

    private var nearby: [FeedPost] {
        social.followsSomeone ? social.followingFeed : social.feed
    }

    private func doubleTap() {
        burst += 1
        guard !social.likeState(of: post).liked else { return }
        Task { await social.toggleLike(post) }
    }
}
