import PhotosUI
import SwiftUI

struct ComposeLibrary: View {
    @Binding var pickerItem: PhotosPickerItem?
    let kind: ComposeKind

    var body: some View {
        PhotosPicker(selection: $pickerItem, matching: kind.library, preferredItemEncoding: .current) {
            Text(kind.pickPrompt)
        }
        .photosPickerStyle(.inline)
        .photosPickerAccessoryVisibility(.hidden, edges: .all)
        .photosPickerDisabledCapabilities(.selectionActions)
        .clipShape(RoundedRectangle(cornerRadius: Radius.card, style: .continuous))
        .id(kind)
    }
}
