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

    init(settings: NodeSettings, deviceId: String?) throws {
        guard let url = URL(string: settings.serverURL), url.host() != nil else { throw NetworkError.invalidURL }
        baseURL = url
        networkKey = settings.networkKey
        self.deviceId = deviceId
    }

    func get<Response: Decodable>(_ path: String, query: [URLQueryItem] = []) async throws -> (Response, RequestStats) {
        try await send(path, method: "GET", query: query, body: nil)
    }

    func post<Response: Decodable>(_ path: String, _ body: some Encodable) async throws -> (Response, RequestStats) {
        try await send(path, method: "POST", query: [], body: try JSONEncoder.snakeCase.encode(body))
    }

    private func send<Response: Decodable>(
        _ path: String, method: String, query: [URLQueryItem], body: Data?
    ) async throws -> (Response, RequestStats) {
        let request = try makeRequest(path, method: method, query: query, body: body)
        let clock = ContinuousClock()
        let start = clock.now
        let (data, response) = try await URLSession.shared.data(for: request)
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

    private func makeRequest(_ path: String, method: String, query: [URLQueryItem], body: Data?) throws -> URLRequest {
        var components = URLComponents(url: baseURL.appending(path: path), resolvingAgainstBaseURL: false)
        if !query.isEmpty { components?.queryItems = query }
        guard let url = components?.url else { throw NetworkError.invalidURL }
        var request = URLRequest(url: url, timeoutInterval: Self.timeout)
        request.httpMethod = method
        request.httpBody = body
        request.setValue("application/json", forHTTPHeaderField: "content-type")
        request.setValue(networkKey, forHTTPHeaderField: "x-network-key")
        if let deviceId { request.setValue(deviceId, forHTTPHeaderField: "x-device-id") }
        return request
    }
}
