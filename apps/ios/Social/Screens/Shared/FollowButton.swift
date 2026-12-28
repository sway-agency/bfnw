import SwiftUI

struct FollowButton: View {
    @Environment(SocialService.self) private var social
    @State private var isSending = false
    @State private var failed = false
    let account: String
    let initialState: FollowState
    var isPrivate = false
    var compact = false

    var body: some View {
        if account != social.myAccount {
            Button { Task { await toggle() } } label: {
                Text(label)
                    .font(.satoshi(compact ? 13 : 15, .bold, relativeTo: .callout))
                    .frame(maxWidth: compact ? nil : .infinity)
                    .padding(.horizontal, compact ? Spacing.m : 0)
                    .padding(.vertical, compact ? 6 : 8)
                    .foregroundStyle(isFilled ? Color.onInk : Color.ink)
                    .background(isFilled ? Color.ink : Color.surface, in: Capsule())
                    .overlay { Capsule().stroke(Color.hairline, lineWidth: isFilled ? 0 : 1) }
            }
            .buttonStyle(PressStyle())
            .disabled(isSending)
            .sensoryFeedback(.selection, trigger: state)
            .sensoryFeedback(.error, trigger: failed)
        }
    }

    private var state: FollowState {
        social.followState(of: account, default: initialState)
    }

    private var isFilled: Bool { state == .none }

    private var label: LocalizedStringKey {
        switch state {
        case .none: "profile.follow"
        case .requested: "profile.requested"
        case .following: "profile.unfollow"
        }
    }

    private func toggle() async {
        let previous = state
        let follows = previous == .none
        isSending = true
        defer { isSending = false }
        let optimistic: FollowState = follows ? (isPrivate ? .requested : .following) : .none
        withAnimation(Motion.springSnap) { social.record(optimistic, of: account) }
        do {
            let confirmed = try await social.setFollow(follows, of: account)
            withAnimation(Motion.springSnap) { social.record(confirmed, of: account) }
        } catch {
            withAnimation(Motion.springSnap) { social.record(previous, of: account) }
            failed.toggle()
        }
    }
}
