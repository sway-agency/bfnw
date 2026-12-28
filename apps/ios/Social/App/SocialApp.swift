import SwiftUI

@main
struct SocialApp: App {
    @State private var model = NodeModel.shared
    @State private var social = SocialService.shared

    init() {
        BackgroundNode.register()
    }

    var body: some Scene {
        WindowGroup {
            AppRoot(welcomeTitle: "welcome.title", welcomeMessage: "welcome.message") {
                MainTabs()
            }
            .environment(model)
            .environment(social)
        }
    }
}
