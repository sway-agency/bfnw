import SwiftUI

struct PhotoPreview: View {
    let photo: PickedPhoto
    var isVideo = false
    let onRemove: () -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: Spacing.s) {
            Image(uiImage: photo.image)
                .resizable()
                .scaledToFit()
                .clipShape(RoundedRectangle(cornerRadius: Radius.card, style: .continuous))
                .overlay {
                    if isVideo {
                        Image(systemName: "play.circle.fill").font(.system(size: 54)).foregroundStyle(.white).shadow(radius: 6)
                    }
                }
                .overlay(alignment: .topTrailing) {
                    Button(action: onRemove) {
                        Image(systemName: "xmark.circle.fill")
                            .font(.title)
                            .symbolRenderingMode(.palette)
                            .foregroundStyle(Color.onInk, Color.ink.opacity(0.6))
                    }
                    .padding(Spacing.s)
                    .accessibilityLabel(Text("compose.remove"))
                }
            if photo.file.origin == .captured {
                Label("post.captured", systemImage: "camera")
                    .font(.caption)
                    .foregroundStyle(Color.subtle)
            }
        }
    }
}
