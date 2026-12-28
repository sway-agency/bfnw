import SwiftUI

struct CommentComposer: View {
    static let maxCharacters = 300
    private static let rowHeight: CGFloat = 40
    private static let sendSide: CGFloat = 32

    @Environment(SocialService.self) private var social
    @State private var text = ""
    @State private var isSending = false
    @State private var failed = false
    @FocusState private var focused: Bool
    let post: FeedPost
    let onSent: () async -> Void

    var body: some View {
        HStack(spacing: Spacing.s + Spacing.xs) {
            ProfileAvatar(hash: social.me.avatar, name: social.me.name, size: Self.rowHeight)
            HStack(spacing: Spacing.s) {
                TextField("comments.placeholder", text: $text, axis: .vertical)
                    .font(.system(size: 15))
                    .lineLimit(1...4)
                    .focused($focused)
                sendButton
            }
            .padding(.leading, Spacing.m)
            .padding(.trailing, 4)
            .padding(.vertical, 4)
            .frame(minHeight: Self.rowHeight)
            .overlay { Capsule().strokeBorder(Color.hairline, lineWidth: 1) }
        }
        .padding(.horizontal, Spacing.m)
        .padding(.vertical, Spacing.s)
        .background(.bar)
        .sensoryFeedback(.error, trigger: failed)
    }

    @ViewBuilder
    private var sendButton: some View {
        if isSending {
            ProgressView().frame(width: Self.sendSide, height: Self.sendSide)
        } else {
            Button { Task { await send() } } label: {
                Icon.arrowUp.image(size: 18)
                    .foregroundStyle(Color.onInk)
                    .frame(width: Self.sendSide, height: Self.sendSide)
                    .background(canSend ? Color.accent : Color.muted, in: Circle())
            }
            .buttonStyle(PressStyle())
            .disabled(!canSend)
            .accessibilityLabel(Text("comments.send"))
        }
    }

    private var trimmed: String { text.trimmingCharacters(in: .whitespacesAndNewlines) }
    private var canSend: Bool { !trimmed.isEmpty && trimmed.count <= Self.maxCharacters }

    private func send() async {
        isSending = true
        defer { isSending = false }
        do {
            try await social.comment(trimmed, on: post)
            text = ""
            focused = false
            await onSent()
        } catch {
            failed.toggle()
        }
    }
}
