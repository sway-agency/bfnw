import SwiftUI

struct AppRoot<Home: View>: View {
    @Environment(NodeModel.self) private var model
    @Environment(\.scenePhase) private var scenePhase
    let welcomeTitle: LocalizedStringKey
    let welcomeMessage: LocalizedStringKey
    @ViewBuilder let home: Home

    var body: some View {
        Group {
            if model.startFailed {
                EmptyState(title: "error.key.title", message: "error.key.message")
            } else if model.hasJoined {
                home
            } else {
                WelcomeView(title: welcomeTitle, message: welcomeMessage)
            }
        }
        .tint(.ink)
        .background(Color.canvas.ignoresSafeArea())
        .task {
            await model.start()
            model.resume()
        }
        .onChange(of: scenePhase) { _, phase in
            handle(phase)
        }
    }

    private func handle(_ phase: ScenePhase) {
        Telemetry.record("scene_phase", ["phase": .string(String(describing: phase))])
        switch phase {
        case .active:
            model.journal.reload()
            model.resume()
        case .background:
            model.pause()
            BackgroundNode.onEnterBackground(model)
        default:
            break
        }
    }
}
