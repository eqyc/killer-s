//! Domain Events for MDG Service
//!
//! Events capture important domain occurrences that other parts of the system
//! may need to react to.

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::aggregates::{BusinessPartnerCategory, BusinessPartnerStatus};
use crate::domain::entities::RoleType;
use crate::domain::value_objects::{BpNumber, BusinessPartnerId};

/// All Business Partner domain events
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "event_type")]
pub enum BusinessPartnerEvent {
    Created(BusinessPartnerCreatedEvent),
    Updated(BusinessPartnerUpdatedEvent),
    StatusChanged(BusinessPartnerStatusChangedEvent),
    RoleAdded(BusinessPartnerRoleAddedEvent),
    RoleRemoved(BusinessPartnerRoleRemovedEvent),
    AddressAdded(BusinessPartnerAddressAddedEvent),
    AddressRemoved(BusinessPartnerAddressRemovedEvent),
    BankAccountAdded(BusinessPartnerBankAccountAddedEvent),
    BankAccountRemoved(BusinessPartnerBankAccountRemovedEvent),
}

impl BusinessPartnerEvent {
    pub fn event_id(&self) -> Uuid {
        match self {
            Self::Created(e) => e.event_id,
            Self::Updated(e) => e.event_id,
            Self::StatusChanged(e) => e.event_id,
            Self::RoleAdded(e) => e.event_id,
            Self::RoleRemoved(e) => e.event_id,
            Self::AddressAdded(e) => e.event_id,
            Self::AddressRemoved(e) => e.event_id,
            Self::BankAccountAdded(e) => e.event_id,
            Self::BankAccountRemoved(e) => e.event_id,
        }
    }

    pub fn occurred_at(&self) -> NaiveDateTime {
        match self {
            Self::Created(e) => e.occurred_at,
            Self::Updated(e) => e.occurred_at,
            Self::StatusChanged(e) => e.occurred_at,
            Self::RoleAdded(e) => e.occurred_at,
            Self::RoleRemoved(e) => e.occurred_at,
            Self::AddressAdded(e) => e.occurred_at,
            Self::AddressRemoved(e) => e.occurred_at,
            Self::BankAccountAdded(e) => e.occurred_at,
            Self::BankAccountRemoved(e) => e.occurred_at,
        }
    }

    pub fn tenant_id(&self) -> &str {
        match self {
            Self::Created(e) => &e.tenant_id,
            Self::Updated(e) => &e.tenant_id,
            Self::StatusChanged(e) => &e.tenant_id,
            Self::RoleAdded(e) => &e.tenant_id,
            Self::RoleRemoved(e) => &e.tenant_id,
            Self::AddressAdded(e) => &e.tenant_id,
            Self::AddressRemoved(e) => &e.tenant_id,
            Self::BankAccountAdded(e) => &e.tenant_id,
            Self::BankAccountRemoved(e) => &e.tenant_id,
        }
    }

    pub fn business_partner_id(&self) -> BusinessPartnerId {
        match self {
            Self::Created(e) => e.business_partner_id,
            Self::Updated(e) => e.business_partner_id,
            Self::StatusChanged(e) => e.business_partner_id,
            Self::RoleAdded(e) => e.business_partner_id,
            Self::RoleRemoved(e) => e.business_partner_id,
            Self::AddressAdded(e) => e.business_partner_id,
            Self::AddressRemoved(e) => e.business_partner_id,
            Self::BankAccountAdded(e) => e.business_partner_id,
            Self::BankAccountRemoved(e) => e.business_partner_id,
        }
    }

    /// Get the event type name for Kafka topic routing
    pub fn event_type_name(&self) -> &'static str {
        match self {
            Self::Created(_) => "business_partner.created",
            Self::Updated(_) => "business_partner.updated",
            Self::StatusChanged(_) => "business_partner.status_changed",
            Self::RoleAdded(_) => "business_partner.role_added",
            Self::RoleRemoved(_) => "business_partner.role_removed",
            Self::AddressAdded(_) => "business_partner.address_added",
            Self::AddressRemoved(_) => "business_partner.address_removed",
            Self::BankAccountAdded(_) => "business_partner.bank_account_added",
            Self::BankAccountRemoved(_) => "business_partner.bank_account_removed",
        }
    }
}

/// Event: Business Partner Created
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusinessPartnerCreatedEvent {
    pub event_id: Uuid,
    pub occurred_at: NaiveDateTime,
    pub tenant_id: String,
    pub business_partner_id: BusinessPartnerId,
    pub bp_number: BpNumber,
    pub category: BusinessPartnerCategory,
    pub name: String,
}

/// Event: Business Partner Updated
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusinessPartnerUpdatedEvent {
    pub event_id: Uuid,
    pub occurred_at: NaiveDateTime,
    pub tenant_id: String,
    pub business_partner_id: BusinessPartnerId,
    pub changed_fields: Vec<String>,
    pub updated_by: String,
}

/// Event: Business Partner Status Changed
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusinessPartnerStatusChangedEvent {
    pub event_id: Uuid,
    pub occurred_at: NaiveDateTime,
    pub tenant_id: String,
    pub business_partner_id: BusinessPartnerId,
    pub old_status: BusinessPartnerStatus,
    pub new_status: BusinessPartnerStatus,
    pub reason: String,
    pub changed_by: String,
}

/// Event: Role Added to Business Partner
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusinessPartnerRoleAddedEvent {
    pub event_id: Uuid,
    pub occurred_at: NaiveDateTime,
    pub tenant_id: String,
    pub business_partner_id: BusinessPartnerId,
    pub role_id: Uuid,
    pub role_type: RoleType,
}

/// Event: Role Removed from Business Partner
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusinessPartnerRoleRemovedEvent {
    pub event_id: Uuid,
    pub occurred_at: NaiveDateTime,
    pub tenant_id: String,
    pub business_partner_id: BusinessPartnerId,
    pub role_id: Uuid,
    pub role_type: RoleType,
}

/// Event: Address Added to Business Partner
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusinessPartnerAddressAddedEvent {
    pub event_id: Uuid,
    pub occurred_at: NaiveDateTime,
    pub tenant_id: String,
    pub business_partner_id: BusinessPartnerId,
    pub address_id: Uuid,
}

/// Event: Address Removed from Business Partner
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusinessPartnerAddressRemovedEvent {
    pub event_id: Uuid,
    pub occurred_at: NaiveDateTime,
    pub tenant_id: String,
    pub business_partner_id: BusinessPartnerId,
    pub address_id: Uuid,
}

/// Event: Bank Account Added to Business Partner
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusinessPartnerBankAccountAddedEvent {
    pub event_id: Uuid,
    pub occurred_at: NaiveDateTime,
    pub tenant_id: String,
    pub business_partner_id: BusinessPartnerId,
    pub bank_account_id: Uuid,
}

/// Event: Bank Account Removed from Business Partner
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusinessPartnerBankAccountRemovedEvent {
    pub event_id: Uuid,
    pub occurred_at: NaiveDateTime,
    pub tenant_id: String,
    pub business_partner_id: BusinessPartnerId,
    pub bank_account_id: Uuid,
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    #[test]
    fn test_event_type_name() {
        let event = BusinessPartnerEvent::Created(BusinessPartnerCreatedEvent {
            event_id: Uuid::new_v4(),
            occurred_at: Utc::now().naive_utc(),
            tenant_id: "tenant-1".to_string(),
            business_partner_id: BusinessPartnerId::new(),
            bp_number: BpNumber::generate("001", 1),
            category: BusinessPartnerCategory::Organization,
            name: "Test Corp".to_string(),
        });

        assert_eq!(event.event_type_name(), "business_partner.created");
    }

    #[test]
    fn test_event_serialization() {
        let event = BusinessPartnerEvent::StatusChanged(BusinessPartnerStatusChangedEvent {
            event_id: Uuid::new_v4(),
            occurred_at: Utc::now().naive_utc(),
            tenant_id: "tenant-1".to_string(),
            business_partner_id: BusinessPartnerId::new(),
            old_status: BusinessPartnerStatus::Active,
            new_status: BusinessPartnerStatus::Blocked,
            reason: "Credit issue".to_string(),
            changed_by: "admin".to_string(),
        });

        let json = serde_json::to_string(&event).unwrap();
        let deserialized: BusinessPartnerEvent = serde_json::from_str(&json).unwrap();

        assert_eq!(event.event_id(), deserialized.event_id());
    }
}
