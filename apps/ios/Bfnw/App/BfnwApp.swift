import SwiftUI

@main
struct BfnwApp: App {
    @State private var model = NodeModel.shared

    init() {
        BackgroundNode.register()
    }

    var body: some Scene {
        WindowGroup {
            HomeView()
                .environment(model)
        }
    }
}
