import Foundation

extension SocialService {
    func media(hash: String) async -> Data? {
        if let cached = mediaCache.object(forKey: hash as NSString) { return cached as Data }
        if let owner = sealedMediaOwners[hash] {
            let opened = await sealedMedia(hash: hash, owner: owner)
            if let opened { mediaCache.setObject(opened as NSData, forKey: hash as NSString) }
            return opened
        }
        let data = try? await retryingSession {
            guard let client = await self.sessionClient() else { throw NetworkError.notRegistered }
            return try await client.raw("/v0/media/\(hash)")
        }
        guard let data else { return nil }
        mediaCache.setObject(data as NSData, forKey: hash as NSString)
        return data
    }

    func videoFile(hash: String, mime: String?) async -> URL? {
        let fileExtension = mime == "video/quicktime" ? "mov" : "mp4"
        let url = FileManager.default.temporaryDirectory.appending(path: "\(hash).\(fileExtension)")
        if FileManager.default.fileExists(atPath: url.path()) { return url }
        guard let data = await media(hash: hash) else { return nil }
        mediaCache.removeObject(forKey: hash as NSString)
        return (try? data.write(to: url)) == nil ? nil : url
    }

    var storyAuthors: [[FeedPost]] {
        var order: [String] = []
        var grouped: [String: [FeedPost]] = [:]
        for story in stories {
            if grouped[story.author] == nil { order.append(story.author) }
            grouped[story.author, default: []].append(story)
        }
        let groups = order.compactMap { grouped[$0] }
        let mine = groups.filter { $0.first?.author == myAccount }
        let unseen = groups.filter { $0.first?.author != myAccount && !$0.allSatisfy { seenStories.contains($0.id) } }
        let seen = groups.filter { $0.first?.author != myAccount && $0.allSatisfy { seenStories.contains($0.id) } }
        return mine + unseen + seen
    }
}
