@preconcurrency import BackgroundTasks
import Foundation

enum BackgroundVerifier {
    static let identifier = "app.bfnw.verify"
    private static let minimumDelay: TimeInterval = 15 * 60

    static func register() {
        BGTaskScheduler.shared.register(forTaskWithIdentifier: identifier, using: .main) { task in
            MainActor.assumeIsolated {
                guard let task = task as? BGProcessingTask else {
                    task.setTaskCompleted(success: false)
                    return
                }
                handle(task)
            }
        }
    }

    static func schedule() throws {
        let request = BGProcessingTaskRequest(identifier: identifier)
        request.requiresExternalPower = true
        request.requiresNetworkConnectivity = false
        request.earliestBeginDate = Date(timeIntervalSinceNow: minimumDelay)
        try BGTaskScheduler.shared.submit(request)
    }

    @MainActor
    private static func handle(_ task: BGProcessingTask) {
        try? schedule()
        let work = Task {
            do {
                RunJournal.append(try await Benchmark.run(trigger: .background))
                task.setTaskCompleted(success: true)
            } catch {
                task.setTaskCompleted(success: false)
            }
        }
        task.expirationHandler = { work.cancel() }
    }
}
