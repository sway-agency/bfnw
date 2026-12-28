import SwiftUI

@main
struct WalletApp: App {
    @State private var model = NodeModel.shared

    init() {
        BackgroundNode.register()
    }

    var body: some Scene {
        WindowGroup {
            AppRoot(welcomeTitle: "welcome.title", welcomeMessage: "welcome.message") {
                HomeView()
            }
            .environment(model)
        }
    }
}
