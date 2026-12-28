import AVFoundation
import SwiftUI

struct AutoplayVideo: View {
    @Environment(SocialService.self) private var social
    @State private var player: AVQueuePlayer?
    @State private var looper: AVPlayerLooper?
    @State private var isMuted = true
    let post: FeedPost
    var fill = true

    var body: some View {
        ZStack {
            if let cover = post.cover { RemoteImage(hash: cover, fill: fill) }
            if let player {
                PlayerView(player: player, fill: fill)
            }
        }
        .overlay(alignment: .bottomTrailing) { muteButton }
        .task(id: post.id) { await prepare() }
        .onAppear { player?.play() }
        .onDisappear { player?.pause() }
        .accessibilityLabel(Text("post.video \(post.handle)"))
    }

    private var muteButton: some View {
        Button {
            isMuted.toggle()
            player?.isMuted = isMuted
        } label: {
            Image(systemName: isMuted ? "speaker.slash.fill" : "speaker.wave.2.fill")
                .font(.caption.weight(.bold))
                .foregroundStyle(.white)
                .padding(Spacing.s)
                .background(.black.opacity(0.45), in: Circle())
        }
        .padding(Spacing.s)
        .accessibilityLabel(Text(isMuted ? "video.unmute" : "video.mute"))
    }

    private func prepare() async {
        guard player == nil, let media = post.media,
              let url = await social.videoFile(hash: media, mime: post.mime) else { return }
        let queue = AVQueuePlayer()
        queue.isMuted = isMuted
        looper = AVPlayerLooper(player: queue, templateItem: AVPlayerItem(url: url))
        player = queue
        queue.play()
    }
}
