mod infrai_client;

use infrai_client::{InfraiClient, InfraiError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServiceError {
    Config(String),
    Infrai(InfraiError),
    InvalidAppointment(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppointmentRequest {
    pub patient_id: String,
    pub appointment_id: String,
    pub channel: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotificationPlan {
    pub cohort: String,
    pub message: String,
}

pub fn plan_notification(flag_value: &str, request: &AppointmentRequest) -> Result<NotificationPlan, ServiceError> {
    if request.patient_id.is_empty() || request.appointment_id.is_empty() {
        return Err(ServiceError::InvalidAppointment("patient_id and appointment_id are required".into()));
    }
    let cohort = if flag_value.eq_ignore_ascii_case("on") || flag_value.eq_ignore_ascii_case("treatment") {
        "treatment"
    } else {
        "control"
    };
    let message = match cohort {
        "treatment" => format!("Appointment {} is confirmed. Reply to reschedule.", request.appointment_id),
        _ => format!("Appointment {} is booked. Contact the clinic for changes.", request.appointment_id),
    };
    Ok(NotificationPlan { cohort: cohort.into(), message })
}

pub async fn assign_notification(flag_key: &str, request: AppointmentRequest) -> Result<NotificationPlan, ServiceError> {
    let client = InfraiClient::from_env().map_err(ServiceError::Infrai)?;
    let _user = client.user(&request.patient_id).await.map_err(ServiceError::Infrai)?;
    let value = client.flag_value(flag_key, &request.patient_id).await.map_err(ServiceError::Infrai)?;
    plan_notification(&value, &request)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn treatment_bucket_gets_patient_safe_confirmation() {
        let request = AppointmentRequest { patient_id: "patient-17".into(), appointment_id: "visit-204".into(), channel: "sms".into() };
        let plan = plan_notification("treatment", &request).unwrap();
        assert_eq!(plan.cohort, "treatment");
        assert_eq!(plan.message, "Appointment visit-204 is confirmed. Reply to reschedule.");
    }
}

fn main() {
    println!("Run the service with a real flag key and user ID: cargo test --offline");
    println!("The library entry point is assign_notification(flag_key, appointment_request).");
}
