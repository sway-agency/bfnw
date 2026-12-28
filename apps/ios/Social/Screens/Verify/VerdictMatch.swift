import SwiftUI

struct VerdictMatch: View {
    private static let thumbnail: CGFloat = 64

    let post: FeedPost
    let label: LocalizedStringKey

    var body: some View {
        NavigationLink(value: PostRoute(post: post)) {
            HStack(spacing: Spacing.m) {
                thumbnail
                VStack(alignment: .leading, spacing: 3) {
                    HStack(spacing: Spacing.xs) {
                        ProfileAvatar(hash: post.authorAvatar, name: post.handle, size: 20)
                        Text("@\(post.handle)").font(.headline).lineLimit(1)
                    }
                    Text(label).font(.caption.weight(.semibold)).foregroundStyle(Color.subtle)
                    HStack(spacing: Spacing.s) {
                        Text(post.date, format: .dateTime.day().month().year())
                        if let height = post.blockHeight {
                            Label("verify.block \(height)", systemImage: "cube").labelStyle(.titleAndIcon)
                        }
                    }
                    .font(.micro)
                    .foregroundStyle(Color.muted)
                }
                Spacer(minLength: 0)
                Image(systemName: "chevron.right").foregroundStyle(Color.muted).accessibilityHidden(true)
            }
            .padding(Spacing.s + Spacing.xs)
            .background(Color.surface, in: RoundedRectangle(cornerRadius: Radius.card, style: .continuous))
        }
        .buttonStyle(PressStyle())
    }

    @ViewBuilder
    private var thumbnail: some View {
        Group {
            if let preview = post.preview {
                RemoteImage(hash: preview, fill: true)
            } else {
                Text(post.text)
                    .font(.micro)
                    .foregroundStyle(Color.subtle)
                    .padding(Spacing.xs)
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
                    .background(Color.hairline)
            }
        }
        .frame(width: Self.thumbnail, height: Self.thumbnail)
        .clipShape(RoundedRectangle(cornerRadius: Radius.field, style: .continuous))
        .overlay(alignment: .bottomTrailing) {
            if post.isVideo {
                Image(systemName: "play.fill").font(.caption2).foregroundStyle(.white).padding(4)
            }
        }
    }
}
