import SwiftUI

@main
struct BfnwApp: App {
    @State private var model = AppModel()

    init() {
        BackgroundVerifier.register()
    }

    var body: some Scene {
        WindowGroup {
            HomeView()
                .environment(model)
        }
    }
}
