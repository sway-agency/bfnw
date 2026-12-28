import PhotosUI
import SwiftUI

struct ComposeToolbar: View {
    @Binding var pickerItem: PhotosPickerItem?
    let filter: PHPickerFilter
    let cameraAvailable: Bool
    let onCamera: () -> Void

    var body: some View {
        HStack(spacing: Spacing.m) {
            if cameraAvailable {
                Button(action: onCamera) {
                    Label("compose.camera", systemImage: "camera.fill")
                }
                .buttonStyle(.borderedProminent)
            }
            PhotosPicker(selection: $pickerItem, matching: filter) {
                Label("compose.library", systemImage: "photo.on.rectangle")
            }
            .buttonStyle(.bordered)
        }
        .font(.headline)
    }
}
