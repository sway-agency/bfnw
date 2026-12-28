import AVFoundation
import SwiftUI

struct ReelPlayer: View {
    @Environment(SocialService.self) private var social
    @State private var player: AVQueuePlayer?
    @State private var looper: AVPlayerLooper?
    let post: FeedPost
    let isPlaying: Bool

    var body: some View {
        Color.black
            .overlay {
                if let cover = post.cover { RemoteImage(hash: cover, fill: true) }
            }
            .overlay {
                if let player { PlayerView(player: player, fill: true) }
            }
            .clipped()
        .task(id: post.id) { await prepare() }
        .onChange(of: isPlaying) { _, playing in apply(playing) }
        .onDisappear { player?.pause() }
        .accessibilityLabel(Text("post.video \(post.handle)"))
    }

    private func prepare() async {
        guard player == nil, let media = post.media,
              let url = await social.videoFile(hash: media, mime: post.mime) else { return }
        let queue = AVQueuePlayer()
        looper = AVPlayerLooper(player: queue, templateItem: AVPlayerItem(url: url))
        player = queue
        apply(isPlaying)
    }

    private func apply(_ playing: Bool) {
        if playing { player?.play() } else { player?.pause() }
    }
}
