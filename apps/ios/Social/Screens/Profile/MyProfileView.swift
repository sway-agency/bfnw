import SwiftUI

struct MyProfileView: View {
    @Environment(NodeModel.self) private var model
    @Environment(SocialService.self) private var social
    @State private var showsSettings = false

    var body: some View {
        NavigationStack {
            Group {
                if let account = social.myAccount {
                    ProfileView(author: account, fallbackName: model.settings.deviceName, isMine: true)
                } else {
                    SkeletonRows(count: 3)
                }
            }
            .socialDestinations()
            .toolbar {
                ToolbarItem(placement: .topBarTrailing) {
                    Button { showsSettings = true } label: {
                        Image(systemName: "gearshape")
                            .overlay(alignment: .topTrailing) {
                                if social.pendingRequests > 0 {
                                    Circle().fill(Color.accent).frame(width: 8, height: 8).offset(x: 3, y: -3)
                                }
                            }
                    }
                        .accessibilityLabel(Text("settings.title"))
                }
            }
        }
        .sheet(isPresented: $showsSettings) {
            SettingsView(account: social.myAccount) { PrivacySection() }
                .socialDestinations()
        }
        .task { _ = await social.ensureProfile() }
    }
}
