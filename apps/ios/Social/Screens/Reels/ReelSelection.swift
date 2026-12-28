import Foundation

struct ReelSelection: Identifiable {
    let reels: [FeedPost]
    let start: String

    var id: String { start }

    init(start post: FeedPost, among posts: [FeedPost]) {
        let videos = posts.filter { $0.kind == .video }
        reels = videos.contains { $0.id == post.id } ? videos : [post] + videos
        start = post.id
    }
}
