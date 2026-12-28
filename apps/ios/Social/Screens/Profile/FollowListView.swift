import SwiftUI

struct FollowListView: View {
    @Environment(SocialService.self) private var social
    @State private var profiles: [Profile]?
    @State private var leaving: Profile?
    let account: String
    let list: FollowList

    private var canRemove: Bool { list == .followers && account == social.myAccount }

    var body: some View {
        List {
            if let profiles {
                if profiles.isEmpty {
                    Text(list == .followers ? "follows.empty.followers" : "follows.empty.following")
                        .font(.bodyText)
                        .foregroundStyle(Color.muted)
                }
                ForEach(profiles) { profile in
                    ProfileRow(profile: profile)
                        .swipeActions {
                            if canRemove {
                                Button("follows.remove", role: .destructive) { leaving = profile }
                            }
                        }
                }
            } else {
                ProgressView()
            }
        }
        .listStyle(.plain)
        .navigationTitle(list == .followers ? "profile.stat.followers" : "profile.stat.following")
        .navigationBarTitleDisplayMode(.inline)
        .confirmationDialog(
            "follows.remove.confirm", isPresented: Binding(get: { leaving != nil }, set: { if !$0 { leaving = nil } }),
            titleVisibility: .visible, presenting: leaving
        ) { profile in
            Button("follows.remove", role: .destructive) { Task { await remove(profile) } }
        } message: { _ in
            Text("follows.remove.hint")
        }
        .task { profiles = await social.profiles(list, of: account) }
        .refreshable { profiles = await social.profiles(list, of: account) }
    }

    private func remove(_ profile: Profile) async {
        try? await social.removeFollower(profile.account)
        profiles = await social.profiles(list, of: account)
    }
}
