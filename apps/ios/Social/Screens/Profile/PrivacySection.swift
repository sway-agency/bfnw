import SwiftUI

struct PrivacySection: View {
    @Environment(SocialService.self) private var social
    @State private var isSaving = false
    @State private var failed = false

    var body: some View {
        Section {
            Toggle("privacy.private", isOn: Binding(get: { social.isPrivate }, set: { value in Task { await save(value) } }))
                .disabled(isSaving)
            NavigationLink(value: RequestsRoute()) {
                LabeledContent("requests.title") {
                    if social.pendingRequests > 0 { Text(social.pendingRequests.formatted()) }
                }
            }
        } header: {
            Text("privacy.title")
        } footer: {
            Text("privacy.private.hint")
        }
        .sensoryFeedback(.error, trigger: failed)
    }

    private func save(_ hidden: Bool) async {
        isSaving = true
        defer { isSaving = false }
        if await social.saveProfile(private: hidden) {
            social.recordDecision()
        } else {
            failed.toggle()
        }
    }
}
