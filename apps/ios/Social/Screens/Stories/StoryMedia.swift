import SwiftUI

struct StoryMedia: View {
    let story: FeedPost

    var body: some View {
        GeometryReader { proxy in
            Group {
                if story.isVideo {
                    AutoplayVideo(post: story)
                } else if let media = story.media {
                    RemoteImage(hash: media, fill: true)
                }
            }
            .frame(width: proxy.size.width, height: proxy.size.height)
            .clipped()
        }
    }
}
