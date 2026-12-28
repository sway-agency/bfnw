import Foundation

extension FeedPost {
    func opened(with body: DraftBody) -> FeedPost {
        var copy = self
        switch body {
        case .photo(let photo, let caption):
            copy.media = photo.hex
            copy.text = caption
        case .video(let video, let cover, let caption):
            copy.media = video.hex
            copy.cover = cover.hex
            copy.text = caption
        case .sweet(let text, let photo):
            copy.text = text
            copy.media = photo?.hex
        case .story(let media):
            copy.media = media.hex
        case .comment(let text):
            copy.text = text
        case .sealed:
            break
        }
        return copy
    }

    func withAuthor(_ profile: Profile) -> FeedPost {
        var copy = self
        copy.authorName = profile.name
        copy.authorAvatar = profile.avatar
        return copy
    }
}

extension Profile {
    func opened(name: String, bio: String, avatar: String?) -> Profile {
        var copy = self
        copy.name = name
        copy.bio = bio
        copy.avatar = avatar
        return copy
    }
}
