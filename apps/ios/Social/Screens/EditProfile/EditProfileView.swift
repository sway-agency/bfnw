import PhotosUI
import SwiftUI

struct EditProfileView: View {
    @Environment(SocialService.self) private var social
    @Environment(\.dismiss) private var dismiss
    @State private var draft = MyProfile(username: "", name: "", bio: "", avatar: nil, isPrivate: false)
    @State private var pickedAvatar: PickedPhoto?
    @State private var pickerItem: PhotosPickerItem?
    @State private var isSaving = false
    @State private var failure: LocalizedStringResource?

    var body: some View {
        NavigationStack {
            Form {
                Section {
                    EditAvatar(hash: draft.avatar, picked: pickedAvatar, name: draft.name, pickerItem: $pickerItem)
                }
                .listRowBackground(Color.clear)
                Section {
                    TextField("profile.edit.name", text: $draft.name)
                        .textContentType(.name)
                    UsernameField(username: $draft.username)
                } footer: {
                    Text("profile.edit.username.rule")
                }
                Section {
                    BioField(bio: $draft.bio)
                } header: {
                    Text("profile.edit.bio")
                }
            }
            .scrollContentBackground(.hidden)
            .background(Color.canvas.ignoresSafeArea())
            .navigationTitle("profile.edit")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar { toolbar }
            .toast($failure)
        }
        .onAppear { draft = social.me }
        .onChange(of: pickerItem) { _, item in Task { await loadAvatar(item) } }
        .interactiveDismissDisabled(isSaving)
    }

    @ToolbarContentBuilder
    private var toolbar: some ToolbarContent {
        ToolbarItem(placement: .cancellationAction) {
            Button("common.cancel") { dismiss() }
        }
        ToolbarItem(placement: .confirmationAction) {
            if isSaving {
                ProgressView()
            } else {
                Button("profile.edit.save") { Task { await save() } }
                    .disabled(!hasChanges)
            }
        }
    }

    private var hasChanges: Bool { draft != social.me || pickedAvatar != nil }

    private func loadAvatar(_ item: PhotosPickerItem?) async {
        guard let item, let data = try? await item.loadTransferable(type: Data.self) else { return }
        pickerItem = nil
        pickedAvatar = PickedPhoto.avatar(data: data)
    }

    private func save() async {
        isSaving = true
        defer { isSaving = false }
        var next = draft
        if let pickedAvatar {
            guard let hash = try? await social.uploadAvatar(pickedAvatar.file) else {
                failure = "profile.edit.failed"
                return
            }
            next.avatar = hash
        }
        let result = await social.save(next)
        guard let problem = message(for: result) else { return dismiss() }
        failure = problem
    }

    private func message(for result: ProfileSaveResult) -> LocalizedStringResource? {
        switch result {
        case .saved: nil
        case .taken: "profile.edit.taken"
        case .invalid(.username): "profile.edit.invalid.username"
        case .invalid(.name): "profile.edit.invalid.name"
        case .invalid(.bio): "profile.edit.invalid.bio"
        case .failed, .invalid(.sealKey): "profile.edit.failed"
        }
    }
}
