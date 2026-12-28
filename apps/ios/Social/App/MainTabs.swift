import SwiftUI

struct MainTabs: View {
    enum Destination: String, Hashable {
        case feed, discover, compose, verify, profile
    }

    private static let refreshInterval: Duration = .seconds(10)

    @Environment(SocialService.self) private var social
    @State private var selection = Destination(rawValue: UserDefaults.standard.string(forKey: "SwayStartTab") ?? "") ?? .feed
    @State private var composing = false
    @State private var toast: LocalizedStringResource?

    var body: some View {
        TabView(selection: tabSelection) {
            Tab("tab.feed", systemImage: "house.fill", value: .feed) {
                FeedView()
            }
            Tab("tab.discover", systemImage: "safari.fill", value: .discover) {
                DiscoverView()
            }
            Tab("tab.compose", systemImage: "plus.app.fill", value: .compose) {
                Color.canvas
            }
            Tab("tab.verify", systemImage: "checkmark.seal.fill", value: .verify) {
                VerifyView()
            }
            Tab("tab.profile", systemImage: "person.crop.circle.fill", value: .profile) {
                MyProfileView()
            }
        }
        .tint(.ink)
        .sheet(isPresented: $composing) {
            ComposeSheet { toast = $0 }
        }
        .toast($toast)
        .task {
            while !Task.isCancelled {
                await social.refresh()
                try? await Task.sleep(for: Self.refreshInterval)
            }
        }
    }

    private var tabSelection: Binding<Destination> {
        Binding {
            selection
        } set: { destination in
            if destination == .compose {
                composing = true
            } else {
                selection = destination
            }
        }
    }
}
