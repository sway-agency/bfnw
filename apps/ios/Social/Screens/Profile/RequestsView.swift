import SwiftUI

struct RequestsView: View {
    @Environment(SocialService.self) private var social
    @State private var requests: [Profile]?
    @State private var failed = false

    var body: some View {
        List {
            if let requests {
                if requests.isEmpty {
                    Text("requests.empty").font(.bodyText).foregroundStyle(Color.muted)
                }
                ForEach(requests) { profile in
                    RequestRow(profile: profile) { accepts in Task { await decide(accepts, for: profile) } }
                }
            } else {
                ProgressView()
            }
        }
        .listStyle(.plain)
        .navigationTitle("requests.title")
        .navigationBarTitleDisplayMode(.inline)
        .sensoryFeedback(.error, trigger: failed)
        .task { requests = await social.requests() }
        .refreshable { requests = await social.requests() }
    }

    private func decide(_ accepts: Bool, for profile: Profile) async {
        do {
            try await social.decide(accepts, for: profile.account)
            withAnimation(Motion.springSnap) { requests?.removeAll { $0.account == profile.account } }
            social.pendingRequests = requests?.count ?? 0
        } catch {
            failed.toggle()
        }
    }
}
