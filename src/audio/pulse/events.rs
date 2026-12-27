use std::net::Shutdown;
use std::os::unix::net::UnixStream;
use std::sync::Arc;

use pulseaudio::protocol::{
    ProtocolError, SubscriptionEvent, SubscriptionEventFacility, SubscriptionEventType,
    SubscriptionMask,
};

use super::connection::PulseConnection;
use crate::audio::{AudioError, AudioEvent, AudioEventListener, DeviceKind};

pub(crate) struct PulseEventSubscription {
    connection: PulseConnection,
    shutdown_socket: UnixStream,
}

impl PulseEventSubscription {
    pub(crate) fn connect_env() -> Result<Self, AudioError> {
        Self::subscribe(PulseConnection::connect_env()?)
    }

    fn subscribe(mut connection: PulseConnection) -> Result<Self, AudioError> {
        connection
            .subscribe(subscription_mask())
            .map_err(event_error)?;
        connection.clear_io_timeouts().map_err(event_error)?;
        let shutdown_socket = connection
            .try_clone_socket()
            .map_err(|error| AudioError::BackendUnavailable(error.to_string()))?;
        Ok(Self {
            connection,
            shutdown_socket,
        })
    }
}

impl AudioEventListener for PulseEventSubscription {
    fn next_event(&mut self) -> Result<AudioEvent, AudioError> {
        loop {
            let event = self
                .connection
                .read_subscription_event()
                .map_err(event_error)?;
            if let Some(event) = map_event(event) {
                return Ok(event);
            }
        }
    }

    fn shutdown_handle(&self) -> Arc<dyn Fn() + Send + Sync> {
        let socket = self.shutdown_socket.try_clone().ok();
        Arc::new(move || {
            if let Some(socket) = &socket {
                let _ = socket.shutdown(Shutdown::Both);
            }
        })
    }
}

fn subscription_mask() -> SubscriptionMask {
    SubscriptionMask::SINK
        | SubscriptionMask::SOURCE
        | SubscriptionMask::SINK_INPUT
        | SubscriptionMask::SERVER
        | SubscriptionMask::CARD
}

fn map_event(event: SubscriptionEvent) -> Option<AudioEvent> {
    match event.event_facility {
        SubscriptionEventFacility::Sink => Some(device_event(event.event_type, DeviceKind::Output)),
        SubscriptionEventFacility::Source => {
            Some(device_event(event.event_type, DeviceKind::Input))
        }
        SubscriptionEventFacility::SinkInput => stream_event(event.event_type),
        SubscriptionEventFacility::Server => Some(AudioEvent::DefaultDeviceChanged),
        SubscriptionEventFacility::Card => Some(AudioEvent::CardChanged),
        _ => None,
    }
}

fn device_event(event_type: SubscriptionEventType, kind: DeviceKind) -> AudioEvent {
    match event_type {
        SubscriptionEventType::New => AudioEvent::DeviceAdded(kind),
        SubscriptionEventType::Changed => AudioEvent::DeviceChanged(kind),
        SubscriptionEventType::Removed => AudioEvent::DeviceRemoved(kind),
    }
}

fn stream_event(event_type: SubscriptionEventType) -> Option<AudioEvent> {
    match event_type {
        SubscriptionEventType::New => Some(AudioEvent::StreamAdded),
        SubscriptionEventType::Changed => Some(AudioEvent::StreamChanged),
        SubscriptionEventType::Removed => Some(AudioEvent::StreamRemoved),
    }
}

fn event_error(error: ProtocolError) -> AudioError {
    match error {
        ProtocolError::Io(_) | ProtocolError::Timeout => {
            AudioError::BackendUnavailable(error.to_string())
        }
        other => AudioError::OperationFailed(other.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use pulseaudio::protocol::{
        Command, SubscriptionEvent, SubscriptionEventFacility, SubscriptionEventType,
        SubscriptionMask,
    };

    use super::{PulseEventSubscription, map_event, subscription_mask};
    use crate::audio::pulse::connection::PulseConnection;
    use crate::audio::pulse::test_support::spawn_server;
    use crate::audio::{AudioEvent, AudioEventListener, DeviceKind};

    #[test]
    fn subscription_requests_device_stream_and_server_events() {
        let (client, server) = spawn_server(|server| {
            let (seq, command) = server.read_command().unwrap();
            match command {
                Command::Subscribe(mask) => {
                    assert_eq!(mask, subscription_mask());
                    assert!(mask.contains(SubscriptionMask::SINK));
                    assert!(mask.contains(SubscriptionMask::SOURCE));
                    assert!(mask.contains(SubscriptionMask::SINK_INPUT));
                    assert!(mask.contains(SubscriptionMask::SERVER));
                    assert!(mask.contains(SubscriptionMask::CARD));
                }
                other => panic!("unexpected command: {other:?}"),
            }
            server.ack(seq);
            server.event(SubscriptionEvent {
                event_facility: SubscriptionEventFacility::Sink,
                event_type: SubscriptionEventType::Changed,
                index: Some(1),
            });
        });
        let connection = PulseConnection::connect_stream(client, &[]).unwrap();
        let mut subscription = PulseEventSubscription::subscribe(connection).unwrap();

        let event = subscription.next_event().unwrap();

        assert_eq!(event, AudioEvent::DeviceChanged(DeviceKind::Output));
        server.join().unwrap();
    }

    #[test]
    fn maps_sink_source_and_stream_events() {
        let event = |facility, event_type| SubscriptionEvent {
            event_facility: facility,
            event_type,
            index: Some(3),
        };

        assert_eq!(
            map_event(event(
                SubscriptionEventFacility::Sink,
                SubscriptionEventType::New
            )),
            Some(AudioEvent::DeviceAdded(DeviceKind::Output))
        );
        assert_eq!(
            map_event(event(
                SubscriptionEventFacility::Source,
                SubscriptionEventType::Removed
            )),
            Some(AudioEvent::DeviceRemoved(DeviceKind::Input))
        );
        assert_eq!(
            map_event(event(
                SubscriptionEventFacility::SinkInput,
                SubscriptionEventType::Changed
            )),
            Some(AudioEvent::StreamChanged)
        );
        assert_eq!(
            map_event(event(
                SubscriptionEventFacility::SinkInput,
                SubscriptionEventType::New
            )),
            Some(AudioEvent::StreamAdded)
        );
        assert_eq!(
            map_event(event(
                SubscriptionEventFacility::SinkInput,
                SubscriptionEventType::Removed
            )),
            Some(AudioEvent::StreamRemoved)
        );
        assert_eq!(
            map_event(event(
                SubscriptionEventFacility::Server,
                SubscriptionEventType::Changed
            )),
            Some(AudioEvent::DefaultDeviceChanged)
        );
        assert_eq!(
            map_event(event(
                SubscriptionEventFacility::Module,
                SubscriptionEventType::New
            )),
            None
        );
    }

    #[test]
    fn ignores_unrelated_events_until_supported_one_arrives() {
        let (client, server) = spawn_server(|server| {
            let (seq, _) = server.read_command().unwrap();
            server.ack(seq);
            server.event(SubscriptionEvent {
                event_facility: SubscriptionEventFacility::Module,
                event_type: SubscriptionEventType::New,
                index: Some(4),
            });
            server.event(SubscriptionEvent {
                event_facility: SubscriptionEventFacility::SinkInput,
                event_type: SubscriptionEventType::Removed,
                index: Some(7),
            });
        });
        let connection = PulseConnection::connect_stream(client, &[]).unwrap();
        let mut subscription = PulseEventSubscription::subscribe(connection).unwrap();

        assert_eq!(
            subscription.next_event().unwrap(),
            AudioEvent::StreamRemoved
        );
        server.join().unwrap();
    }

    #[test]
    fn shutdown_handle_unblocks_pending_event_read() {
        let (client, server) = spawn_server(|server| {
            let (seq, _) = server.read_command().unwrap();
            server.ack(seq);
            server.sleep(Duration::from_secs(2));
        });
        let connection = PulseConnection::connect_stream(client, &[]).unwrap();
        let mut subscription = PulseEventSubscription::subscribe(connection).unwrap();
        let shutdown = subscription.shutdown_handle();

        let reader = std::thread::spawn(move || subscription.next_event());
        std::thread::sleep(Duration::from_millis(50));
        shutdown();

        assert!(reader.join().unwrap().is_err());
        server.join().unwrap();
    }
}
