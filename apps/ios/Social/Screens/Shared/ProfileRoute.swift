struct ProfileRoute: Hashable {
    let account: String
}

struct PostRoute: Hashable {
    let post: FeedPost
}

struct FollowListRoute: Hashable {
    let account: String
    let list: FollowList
}

struct RequestsRoute: Hashable {}
