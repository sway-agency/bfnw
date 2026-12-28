import Foundation

enum NetworkError: Error {
    case invalidURL
    case status(Int, String)
    case notRegistered
}

struct RequestStats: Sendable {
    let path: String
    let status: Int
    let latencyUs: Int
    let requestBytes: Int
    let responseBytes: Int

    var telemetry: [String: JSONValue] {
        [
            "path": .string(path),
            "status": .number(status),
            "latency_us": .number(latencyUs),
            "request_bytes": .number(requestBytes),
            "response_bytes": .number(responseBytes),
        ]
    }
}

struct NetworkClient: Sendable {
    private static let timeout: TimeInterval = 20

    let baseURL: URL
    let networkKey: String
    let deviceId: String?
    let socialToken: String?

    init(settings: NodeSettings, deviceId: String?, socialToken: String? = nil) throws {
        guard let url = settings.server else { throw NetworkError.invalidURL }
        baseURL = url
        networkKey = settings.networkKey.trimmingCharacters(in: .whitespacesAndNewlines)
        self.deviceId = deviceId
        self.socialToken = socialToken
    }

    func get<Response: Decodable>(_ path: String, query: [URLQueryItem] = []) async throws -> (Response, RequestStats) {
        try await send(path, method: "GET", query: query, body: nil, contentType: "application/json")
    }

    func post<Response: Decodable>(_ path: String, _ body: some Encodable) async throws -> (Response, RequestStats) {
        try await send(path, method: "POST", query: [], body: try JSONEncoder.snakeCase.encode(body), contentType: "application/json")
    }

    func raw(_ path: String) async throws -> Data {
        let request = try makeRequest(path, method: "GET", query: [], body: nil, contentType: "application/json")
        let (data, response) = try await PinnedTrust.session.data(for: request)
        let status = (response as? HTTPURLResponse)?.statusCode ?? 0
        guard (200..<300).contains(status) else { throw NetworkError.status(status, "") }
        return data
    }

    func put(_ path: String, _ body: some Encodable) async throws {
        let request = try makeRequest(
            path, method: "PUT", query: [], body: try JSONEncoder.snakeCase.encode(body), contentType: "application/json"
        )
        let (_, response) = try await PinnedTrust.session.data(for: request)
        let status = (response as? HTTPURLResponse)?.statusCode ?? 0
        guard (200..<300).contains(status) else { throw NetworkError.status(status, "") }
    }

    fileprivate func send<Response: Decodable>(
        _ path: String, method: String, query: [URLQueryItem], body: Data?, contentType: String,
        headers: [String: String] = [:]
    ) async throws -> (Response, RequestStats) {
        var request = try makeRequest(path, method: method, query: query, body: body, contentType: contentType)
        for (name, value) in headers { request.setValue(value, forHTTPHeaderField: name) }
        let clock = ContinuousClock()
        let start = clock.now
        let (data, response) = try await PinnedTrust.session.data(for: request)
        let status = (response as? HTTPURLResponse)?.statusCode ?? 0
        let stats = RequestStats(
            path: path,
            status: status,
            latencyUs: Clock.microseconds(clock.now - start),
            requestBytes: body?.count ?? 0,
            responseBytes: data.count
        )
        guard (200..<300).contains(status) else {
            let failure = try? JSONDecoder.snakeCase.decode(ServerFailure.self, from: data)
            throw NetworkError.status(status, failure?.error ?? "")
        }
        return (try JSONDecoder.snakeCase.decode(Response.self, from: data), stats)
    }

    private func makeRequest(
        _ path: String, method: String, query: [URLQueryItem], body: Data?, contentType: String
    ) throws -> URLRequest {
        var components = URLComponents(url: baseURL.appending(path: path), resolvingAgainstBaseURL: false)
        if !query.isEmpty { components?.queryItems = query }
        guard let url = components?.url else { throw NetworkError.invalidURL }
        var request = URLRequest(url: url, timeoutInterval: Self.timeout)
        request.httpMethod = method
        request.httpBody = body
        request.setValue(contentType, forHTTPHeaderField: "content-type")
        request.setValue(networkKey, forHTTPHeaderField: "x-network-key")
        if let deviceId { request.setValue(deviceId, forHTTPHeaderField: "x-device-id") }
        if let socialToken { request.setValue(socialToken, forHTTPHeaderField: "x-social-token") }
        return request
    }
}

extension NetworkClient {
    func upload<Response: Decodable>(
        _ path: String, data: Data, type: String, headers: [String: String] = [:]
    ) async throws -> (Response, RequestStats) {
        try await send(path, method: "POST", query: [], body: data, contentType: type, headers: headers)
    }

    func publicURL(_ path: String) -> URL {
        baseURL.appending(path: path)
    }
}
