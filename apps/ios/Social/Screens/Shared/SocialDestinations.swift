import SwiftUI

extension View {
    func socialDestinations() -> some View {
        navigationDestination(for: ProfileRoute.self) { ProfileView(author: $0.account) }
            .navigationDestination(for: PostRoute.self) { PostDetailView(post: $0.post) }
            .navigationDestination(for: FollowListRoute.self) { FollowListView(account: $0.account, list: $0.list) }
            .navigationDestination(for: RequestsRoute.self) { _ in RequestsView() }
    }
}
