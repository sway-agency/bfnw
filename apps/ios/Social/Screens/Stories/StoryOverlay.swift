import SwiftUI

struct StoryOverlay: View {
    let story: FeedPost
    let count: Int
    let index: Int
    let progress: CGFloat
    let onClose: () -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: Spacing.s) {
            HStack(spacing: 3) {
                ForEach(0..<count, id: \.self) { position in
                    GeometryReader { proxy in
                        Capsule().fill(.white.opacity(0.35))
                            .overlay(alignment: .leading) {
                                Capsule().fill(.white).frame(width: proxy.size.width * fill(position))
                            }
                    }
                    .frame(height: 2.5)
                }
            }
            HStack(spacing: Spacing.s) {
                ProfileAvatar(hash: story.authorAvatar, name: story.handle, size: 32)
                Text(story.handle).font(.callout.weight(.bold))
                SignedBadge(isInscribed: story.isInscribed)
                Text(ShortAge.text(since: story.date))
                    .font(.micro)
                    .opacity(0.8)
                Spacer()
                Button(action: onClose) {
                    Image(systemName: "xmark").font(.title3.weight(.semibold)).padding(Spacing.s)
                }
                .accessibilityLabel(Text("common.close"))
            }
            .foregroundStyle(.white)
            .shadow(color: .black.opacity(0.4), radius: 4)
        }
        .padding(.horizontal, Spacing.s + Spacing.xs)
        .padding(.top, Spacing.s)
    }

    private func fill(_ position: Int) -> CGFloat {
        if position < index { return 1 }
        return position == index ? progress : 0
    }
}
