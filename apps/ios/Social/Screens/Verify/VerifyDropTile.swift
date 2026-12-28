import PhotosUI
import SwiftUI

struct VerifyDropTile: View {
    @Binding var pickerItem: PhotosPickerItem?
    let file: VerifiedFile?

    var body: some View {
        PhotosPicker(selection: $pickerItem, matching: .any(of: [.images, .videos])) {
            ZStack {
                if let preview = file?.preview {
                    Image(uiImage: preview)
                        .resizable()
                        .scaledToFill()
                        .frame(maxWidth: .infinity, maxHeight: .infinity)
                        .clipped()
                    badge
                } else {
                    placeholder
                }
            }
            .frame(maxWidth: .infinity)
            .frame(height: 240)
            .background(Color.surface)
            .clipShape(RoundedRectangle(cornerRadius: Radius.card, style: .continuous))
            .overlay {
                RoundedRectangle(cornerRadius: Radius.card, style: .continuous)
                    .strokeBorder(Color.hairline, style: StrokeStyle(lineWidth: 1.5, dash: file == nil ? [7, 6] : []))
            }
        }
        .buttonStyle(PressStyle())
    }

    private var placeholder: some View {
        VStack(spacing: Spacing.s) {
            Image(systemName: "photo.on.rectangle.angled")
                .font(.system(size: 36, weight: .regular))
                .foregroundStyle(Color.subtle)
                .accessibilityHidden(true)
            Text("verify.pick.title").font(.headline).foregroundStyle(Color.ink)
            Text("verify.pick.subtitle").font(.caption).foregroundStyle(Color.muted)
        }
        .padding(Spacing.l)
    }

    private var badge: some View {
        VStack {
            Spacer()
            HStack(spacing: Spacing.xs) {
                Image(systemName: file?.isVideo == true ? "video.fill" : "photo.fill").accessibilityHidden(true)
                Text("verify.pick.another")
            }
            .font(.caption.weight(.semibold))
            .padding(.horizontal, Spacing.m)
            .padding(.vertical, Spacing.s)
            .foregroundStyle(.white)
            .background(.black.opacity(0.55), in: Capsule())
            .padding(Spacing.m)
        }
    }
}
