import SwiftUI

struct PostTile: View {
    let post: FeedPost
    var aspectRatio: CGFloat = 1

    var body: some View {
        Color.surface
            .aspectRatio(aspectRatio, contentMode: .fit)
            .overlay { content }
            .clipped()
            .overlay(alignment: .topTrailing) { badge }
            .contentShape(Rectangle())
            .accessibilityElement(children: .ignore)
            .accessibilityLabel(Text(post.isVideo ? "post.video \(post.handle)" : "post.photo \(post.handle)"))
    }

    @ViewBuilder
    private var content: some View {
        if let preview = post.preview {
            RemoteImage(hash: preview, fill: true)
        } else {
            Text(post.text)
                .font(.satoshi(14, .bold, relativeTo: .caption))
                .foregroundStyle(Color.onInk)
                .lineLimit(5)
                .padding(Spacing.s)
                .frame(maxWidth: .infinity, maxHeight: .infinity)
                .background(Color.ink)
        }
    }

    @ViewBuilder
    private var badge: some View {
        if let symbol {
            Image(systemName: symbol)
                .font(.caption)
                .foregroundStyle(.white)
                .shadow(radius: 2)
                .padding(6)
        }
    }

    private var symbol: String? {
        if post.isVideo { return "play.fill" }
        if post.isRepost { return "arrow.2.squarepath" }
        return post.isCaptured ? "camera.fill" : nil
    }
}
