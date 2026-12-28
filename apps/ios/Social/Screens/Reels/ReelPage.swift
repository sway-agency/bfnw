import SwiftUI

struct ReelPage: View {
    private static let actionsLift: CGFloat = 190
    private static let actionsColumn: CGFloat = 72

    @Environment(SocialService.self) private var social
    @State private var showsComments = false
    @State private var isPaused = false
    @State private var burst = 0
    let post: FeedPost
    let isActive: Bool

    var body: some View {
        ZStack {
            ReelPlayer(post: post, isPlaying: isActive && !isPaused)
            ReelBottomBlur()
            if isPaused {
                Image(systemName: "play.fill")
                    .font(.system(size: 54))
                    .foregroundStyle(.white.opacity(0.85))
                    .allowsHitTesting(false)
            }
            HeartBurst(trigger: burst)
        }
        .contentShape(Rectangle())
        .onTapGesture(count: 2) { doubleTap() }
        .onTapGesture { isPaused.toggle() }
        .overlay(alignment: .bottomLeading) { caption }
        .overlay(alignment: .bottomTrailing) { actions }
        .onChange(of: isActive) { isPaused = false }
        .sheet(isPresented: $showsComments) { CommentsSheet(post: post) }
    }

    private var caption: some View {
        ReelCaption(post: post)
            .padding(.leading, Spacing.m)
            .padding(.trailing, Self.actionsColumn)
            .padding(.bottom, Spacing.xl)
    }

    private var actions: some View {
        ReelActions(post: post) { showsComments = true }
            .padding(.trailing, Spacing.m)
            .padding(.bottom, Self.actionsLift)
    }

    private func doubleTap() {
        burst += 1
        guard !social.likeState(of: post).liked else { return }
        Task { await social.toggleLike(post) }
    }
}
