import SwiftUI

struct ComposeEditor: View {
    let kind: ComposeKind
    @Binding var text: String
    @Binding var photo: PickedPhoto?
    @Binding var video: PickedVideo?
    let isLoading: Bool

    var body: some View {
        VStack(alignment: .leading, spacing: Spacing.m) {
            if kind == .sweet { textField }
            if isLoading {
                ProgressView().frame(maxWidth: .infinity, minHeight: 160)
            } else if let video {
                PhotoPreview(photo: video.cover, isVideo: true) { self.video = nil }
            } else if let photo {
                PhotoPreview(photo: photo) { self.photo = nil }
            }
            if kind.hasText && kind != .sweet { textField }
        }
    }

    private var textField: some View {
        VStack(alignment: .trailing, spacing: Spacing.xs) {
            TextField(kind == .sweet ? "compose.sweet.placeholder" : "compose.caption.placeholder", text: $text, axis: .vertical)
                .font(.satoshi(kind == .sweet ? 21 : 17, .medium, relativeTo: .body))
                .lineLimit(kind == .sweet ? 3...8 : 1...6)
            if kind == .sweet {
                Text("\(text.count)/\(ComposedPost.sweetMaxCharacters)")
                    .font(.micro.monospacedDigit())
                    .foregroundStyle(text.count > ComposedPost.sweetMaxCharacters ? Color.accent : Color.muted)
            }
        }
    }
}
