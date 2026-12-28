import PhotosUI
import SwiftUI

struct EditAvatar: View {
    private static let side: CGFloat = 96

    let hash: String?
    let picked: PickedPhoto?
    let name: String
    @Binding var pickerItem: PhotosPickerItem?

    var body: some View {
        PhotosPicker(selection: $pickerItem, matching: .images) {
            VStack(spacing: Spacing.s) {
                avatar
                    .frame(width: Self.side, height: Self.side)
                    .clipShape(Circle())
                Text("profile.edit.photo")
                    .font(.callout.weight(.semibold))
                    .foregroundStyle(Color.accent)
            }
            .frame(maxWidth: .infinity)
        }
        .buttonStyle(.plain)
    }

    @ViewBuilder
    private var avatar: some View {
        if let picked {
            Image(uiImage: picked.image).resizable().scaledToFill()
        } else {
            ProfileAvatar(hash: hash, name: name, size: Self.side)
        }
    }
}
