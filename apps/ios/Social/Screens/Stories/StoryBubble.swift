import SwiftUI

struct StoryBubble: View {
    enum RingState { case add, unseen, seen }

    let name: String
    let preview: String?
    var label: LocalizedStringKey?
    let state: RingState

    var body: some View {
        VStack(spacing: Spacing.xs) {
            ZStack {
                Circle()
                    .strokeBorder(ring, lineWidth: state == .unseen ? 2.5 : 1)
                    .frame(width: 70, height: 70)
                avatar
                    .frame(width: 60, height: 60)
                    .clipShape(Circle())
            }
            .overlay(alignment: .bottomTrailing) {
                if state == .add {
                    Image(systemName: "plus.circle.fill")
                        .font(.title3)
                        .symbolRenderingMode(.palette)
                        .foregroundStyle(Color.onInk, Color.accent)
                        .background(Color.canvas, in: Circle())
                }
            }
            caption
                .font(.micro)
                .foregroundStyle(Color.ink)
                .lineLimit(1)
                .frame(width: 72)
        }
        .accessibilityElement(children: .combine)
        .accessibilityAddTraits(.isButton)
    }

    private var caption: Text {
        if let label { return Text(label) }
        return Text(name)
    }

    @ViewBuilder
    private var avatar: some View {
        if let preview {
            RemoteImage(hash: preview, fill: true)
        } else {
            Avatar(name: name, size: 60)
        }
    }

    private var ring: AnyShapeStyle {
        switch state {
        case .unseen: AnyShapeStyle(LinearGradient(colors: [Color.accent, Color.success], startPoint: .topTrailing, endPoint: .bottomLeading))
        case .seen, .add: AnyShapeStyle(Color.hairline)
        }
    }
}
