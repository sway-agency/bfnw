import PhotosUI
import SwiftUI

struct ComposeSheet: View {
    @Environment(SocialService.self) private var social
    @Environment(\.dismiss) private var dismiss
    @State private var kind: ComposeKind
    @State private var text = ""
    @State private var photo: PickedPhoto?
    @State private var video: PickedVideo?
    @State private var pickerItem: PhotosPickerItem?
    @State private var showsCamera = false
    @State private var isLoading = false
    @State private var isPublishing = false
    @State private var failure: LocalizedStringResource?
    let onPublished: (LocalizedStringResource) -> Void

    init(kind: ComposeKind = .photo, onPublished: @escaping (LocalizedStringResource) -> Void) {
        _kind = State(initialValue: kind)
        self.onPublished = onPublished
    }

    var body: some View {
        NavigationStack {
            VStack(alignment: .leading, spacing: Spacing.m) {
                Picker("compose.kind", selection: $kind) {
                    ForEach(ComposeKind.allCases, id: \.self) { Text($0.label).tag($0) }
                }
                .pickerStyle(.segmented)
                if showsLibrary {
                    ComposeLibrary(pickerItem: $pickerItem, kind: kind)
                } else {
                    ScrollView {
                        ComposeEditor(kind: kind, text: $text, photo: $photo, video: $video, isLoading: isLoading)
                    }
                    if kind == .sweet && photo == nil {
                        ComposeToolbar(pickerItem: $pickerItem, filter: kind.library, cameraAvailable: cameraAvailable) {
                            showsCamera = true
                        }
                    }
                }
                Text("compose.signature").font(.caption).foregroundStyle(Color.muted)
            }
            .padding(Spacing.m)
            .background(Color.canvas.ignoresSafeArea())
            .navigationTitle("compose.title")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar { toolbar }
            .toast($failure)
        }
        .fullScreenCover(isPresented: $showsCamera) {
            CameraPicker { photo = $0; video = nil }.ignoresSafeArea()
        }
        .onChange(of: pickerItem) { _, item in Task { await load(item) } }
        .onChange(of: kind) { discardIncompatibleMedia() }
        .interactiveDismissDisabled(isPublishing)
    }

    @ToolbarContentBuilder
    private var toolbar: some ToolbarContent {
        ToolbarItem(placement: .cancellationAction) {
            Button("common.cancel") { dismiss() }
        }
        if cameraAvailable && kind != .sweet {
            ToolbarItem(placement: .topBarTrailing) {
                Button { showsCamera = true } label: { Image(systemName: "camera") }
                    .accessibilityLabel(Text("compose.camera"))
            }
        }
        ToolbarItem(placement: .confirmationAction) {
            if isPublishing {
                ProgressView()
            } else {
                Button("compose.publish") { Task { await publish() } }
                    .disabled(composed == nil)
            }
        }
    }

    private var showsLibrary: Bool {
        kind != .sweet && photo == nil && video == nil && !isLoading
    }

    private var cameraAvailable: Bool { CameraPicker.isAvailable && kind.acceptsPhoto }

    private var composed: ComposedPost? {
        let trimmed = text.trimmingCharacters(in: .whitespacesAndNewlines)
        switch kind {
        case .photo: return photo.map { .photo($0.file, caption: trimmed) }
        case .video: return video.map { .video($0.file, cover: $0.cover.file, caption: trimmed) }
        case .sweet:
            guard !trimmed.isEmpty, trimmed.count <= ComposedPost.sweetMaxCharacters else { return nil }
            return .sweet(trimmed, photo: photo?.file)
        case .story: return (video?.file ?? photo?.file).map { .story($0) }
        }
    }

    private func discardIncompatibleMedia() {
        if !kind.acceptsVideo { video = nil }
        if !kind.acceptsPhoto { photo = nil }
    }

    private func load(_ item: PhotosPickerItem?) async {
        guard let item else { return }
        pickerItem = nil
        isLoading = true
        defer { isLoading = false }
        if kind.acceptsVideo, let movie = try? await item.loadTransferable(type: MovieFile.self) {
            video = await PickedVideo.load(movie, origin: .imported)
            photo = nil
            if video == nil { failure = "compose.video.failed" }
        } else if let data = try? await item.loadTransferable(type: Data.self) {
            photo = PickedPhoto(data: data, origin: .imported)
            video = nil
        }
    }

    private func publish() async {
        guard let composed else { return }
        isPublishing = true
        defer { isPublishing = false }
        do {
            _ = try await social.publish(composed)
            onPublished(kind == .story ? "compose.story.published" : "compose.published")
            dismiss()
        } catch {
            failure = "compose.failed"
        }
    }
}
