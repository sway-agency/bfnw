import CryptoKit
import Foundation

final class PinnedTrust: NSObject, URLSessionDelegate, Sendable {
    static let session = URLSession(configuration: .default, delegate: PinnedTrust(pin: bundledPin), delegateQueue: nil)

    private static var bundledPin: String {
        (Bundle.main.object(forInfoDictionaryKey: "SwayServerPin") as? String ?? "")
            .trimmingCharacters(in: .whitespacesAndNewlines)
            .lowercased()
    }

    private let pin: String

    init(pin: String) {
        self.pin = pin
    }

    func urlSession(
        _ session: URLSession, didReceive challenge: URLAuthenticationChallenge
    ) async -> (URLSession.AuthChallengeDisposition, URLCredential?) {
        guard challenge.protectionSpace.authenticationMethod == NSURLAuthenticationMethodServerTrust,
              let trust = challenge.protectionSpace.serverTrust, !pin.isEmpty else {
            return (.performDefaultHandling, nil)
        }
        guard Self.fingerprint(of: trust) == pin else { return (.cancelAuthenticationChallenge, nil) }
        return (.useCredential, URLCredential(trust: trust))
    }

    private static func fingerprint(of trust: SecTrust) -> String? {
        guard let chain = SecTrustCopyCertificateChain(trust) as? [SecCertificate], let leaf = chain.first else {
            return nil
        }
        let der = SecCertificateCopyData(leaf) as Data
        return SHA256.hash(data: der).map { String(format: "%02x", $0) }.joined()
    }
}
