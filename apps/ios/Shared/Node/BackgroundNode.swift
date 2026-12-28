@preconcurrency import BackgroundTasks
import Foundation
import UIKit

@MainActor
enum BackgroundNode {
    static let refresh = "app.bfnw.refresh"
    static let processing = "app.bfnw.verify"
    private static let refreshDelay: TimeInterval = 15 * 60
    private static let processingDelay: TimeInterval = 60 * 60
    private static var graceTask = UIBackgroundTaskIdentifier.invalid

    static func register() {
        for identifier in [refresh, processing] {
            BGTaskScheduler.shared.register(forTaskWithIdentifier: identifier, using: .main) { task in
                MainActor.assumeIsolated { handle(task) }
            }
        }
    }

    static func schedule() {
        let refreshRequest = BGAppRefreshTaskRequest(identifier: refresh)
        refreshRequest.earliestBeginDate = Date(timeIntervalSinceNow: refreshDelay)
        let processingRequest = BGProcessingTaskRequest(identifier: processing)
        processingRequest.requiresNetworkConnectivity = true
        processingRequest.requiresExternalPower = false
        processingRequest.earliestBeginDate = Date(timeIntervalSinceNow: processingDelay)
        for request in [refreshRequest as BGTaskRequest, processingRequest] {
            do {
                try BGTaskScheduler.shared.submit(request)
                Telemetry.record("bg_task_scheduled", ["identifier": .string(request.identifier)])
            } catch {
                Telemetry.error("schedule_\(request.identifier)", error)
            }
        }
    }

    static func onEnterBackground(_ model: NodeModel) {
        schedule()
        endGrace()
        graceTask = UIApplication.shared.beginBackgroundTask(withName: "final-sync") {
            MainActor.assumeIsolated {
                Telemetry.record("bg_grace_expired")
                endGrace()
            }
        }
        Task {
            await model.tick(trigger: "enter_background")
            endGrace()
        }
    }

    private static func endGrace() {
        guard graceTask != .invalid else { return }
        UIApplication.shared.endBackgroundTask(graceTask)
        graceTask = .invalid
    }

    private static func handle(_ task: BGTask) {
        let clock = ContinuousClock()
        let start = clock.now
        Telemetry.record("bg_task_start", ["identifier": .string(task.identifier)])
        schedule()
        let work = Task {
            let model = NodeModel.shared
            await model.start()
            if task.identifier == processing {
                await model.runBenchmark(.background)
            }
            await model.tick(trigger: task.identifier)
            Telemetry.record("bg_task_end", [
                "identifier": .string(task.identifier),
                "cancelled": .bool(Task.isCancelled),
                "duration_us": .number(Clock.microseconds(clock.now - start)),
            ])
            await model.flush()
            task.setTaskCompleted(success: !Task.isCancelled)
        }
        task.expirationHandler = {
            MainActor.assumeIsolated {
                Telemetry.record("bg_task_expired", ["identifier": .string(task.identifier)])
            }
            work.cancel()
        }
    }
}
