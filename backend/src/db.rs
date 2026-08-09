use app_core::{Customer, Product, Project};
use async_trait::async_trait;
use aws_sdk_dynamodb::Client;
use serde::{de::DeserializeOwned, Serialize};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

/// Storage backend for projects, customers, and products.
#[async_trait]
pub trait Database: Send + Sync {
    /// Retrieve all projects
    async fn get_projects(&self) -> Result<Vec<Project>, String>;
    /// Retrieve all customers
    async fn get_customers(&self) -> Result<Vec<Customer>, String>;
    /// Retrieve all products
    async fn get_products(&self) -> Result<Vec<Product>, String>;

    /// Create or update a project (Upsert)
    async fn put_project(&self, p: Project) -> Result<(), String>;
    /// Create or update a customer (Upsert)
    async fn put_customer(&self, c: Customer) -> Result<(), String>;
    /// Create or update a product (Upsert)
    async fn put_product(&self, p: Product) -> Result<(), String>;

    /// Delete a project by ID
    async fn delete_project(&self, id: usize) -> Result<(), String>;
    /// Delete a customer by ID
    async fn delete_customer(&self, id: usize) -> Result<(), String>;
    /// Delete a product by ID
    async fn delete_product(&self, id: usize) -> Result<(), String>;

    /// Update an existing project
    async fn update_project(&self, p: Project) -> Result<(), String>;
    /// Update an existing customer
    async fn update_customer(&self, c: Customer) -> Result<(), String>;
    /// Update an existing product
    async fn update_product(&self, p: Product) -> Result<(), String>;
}

// --- DynamoDB Implementation ---

/// Implementation of Database trait using AWS DynamoDB
pub struct DynamoDatabase {
    client: Client,
    table_projects: String,
    table_customers: String,
    table_products: String,
}

impl DynamoDatabase {
    /// Create a new DynamoDatabase instance
    pub fn new(
        client: Client,
        table_projects: String,
        table_customers: String,
        table_products: String,
    ) -> Self {
        Self {
            client,
            table_projects,
            table_customers,
            table_products,
        }
    }

    async fn scan<T: DeserializeOwned>(&self, table_name: &str) -> Result<Vec<T>, String> {
        let resp = self
            .client
            .scan()
            .table_name(table_name)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        if let Some(items) = resp.items {
            let parsed: Result<Vec<T>, _> = serde_dynamo::from_items(items);
            parsed.map_err(|e| e.to_string())
        } else {
            Ok(vec![])
        }
    }

    async fn put<T: Serialize>(&self, table_name: &str, item: T) -> Result<(), String> {
        let item = serde_dynamo::to_item(item).map_err(|e| e.to_string())?;
        self.client
            .put_item()
            .table_name(table_name)
            .set_item(Some(item))
            .send()
            .await
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    async fn delete(&self, table_name: &str, id: usize) -> Result<(), String> {
        self.client
            .delete_item()
            .table_name(table_name)
            .key(
                "id",
                aws_sdk_dynamodb::types::AttributeValue::N(id.to_string()),
            )
            .send()
            .await
            .map_err(|e| e.to_string())?;
        Ok(())
    }
}

#[async_trait]
impl Database for DynamoDatabase {
    async fn get_projects(&self) -> Result<Vec<Project>, String> {
        self.scan(&self.table_projects).await
    }
    async fn get_customers(&self) -> Result<Vec<Customer>, String> {
        self.scan(&self.table_customers).await
    }
    async fn get_products(&self) -> Result<Vec<Product>, String> {
        self.scan(&self.table_products).await
    }

    async fn put_project(&self, p: Project) -> Result<(), String> {
        self.put(&self.table_projects, p).await
    }
    async fn put_customer(&self, c: Customer) -> Result<(), String> {
        self.put(&self.table_customers, c).await
    }
    async fn put_product(&self, p: Product) -> Result<(), String> {
        self.put(&self.table_products, p).await
    }

    // DynamoDB PutItem acts as Upsert (Update) if PK exists
    async fn update_project(&self, p: Project) -> Result<(), String> {
        self.put(&self.table_projects, p).await
    }
    async fn update_customer(&self, c: Customer) -> Result<(), String> {
        self.put(&self.table_customers, c).await
    }
    async fn update_product(&self, p: Product) -> Result<(), String> {
        self.put(&self.table_products, p).await
    }

    async fn delete_project(&self, id: usize) -> Result<(), String> {
        self.delete(&self.table_projects, id).await
    }
    async fn delete_customer(&self, id: usize) -> Result<(), String> {
        self.delete(&self.table_customers, id).await
    }
    async fn delete_product(&self, id: usize) -> Result<(), String> {
        self.delete(&self.table_products, id).await
    }
}

// --- In-Memory Implementation (For Testing) ---

/// In-memory implementation of Database trait for testing
#[derive(Default, Clone)]
pub struct InMemoryDatabase {
    /// Thread-safe storage for projects
    pub projects: Arc<Mutex<HashMap<usize, Project>>>,
    /// Thread-safe storage for customers
    pub customers: Arc<Mutex<HashMap<usize, Customer>>>,
    /// Thread-safe storage for products
    pub products: Arc<Mutex<HashMap<usize, Product>>>,
}

impl InMemoryDatabase {
    /// Create a new empty InMemoryDatabase
    pub fn new() -> Self {
        Self::default()
    }
}

#[async_trait]
impl Database for InMemoryDatabase {
    async fn get_projects(&self) -> Result<Vec<Project>, String> {
        let map = self.projects.lock().unwrap();
        Ok(map.values().cloned().collect())
    }
    async fn get_customers(&self) -> Result<Vec<Customer>, String> {
        let map = self.customers.lock().unwrap();
        Ok(map.values().cloned().collect())
    }
    async fn get_products(&self) -> Result<Vec<Product>, String> {
        let map = self.products.lock().unwrap();
        Ok(map.values().cloned().collect())
    }

    async fn put_project(&self, p: Project) -> Result<(), String> {
        self.projects.lock().unwrap().insert(p.id, p);
        Ok(())
    }
    async fn put_customer(&self, c: Customer) -> Result<(), String> {
        self.customers.lock().unwrap().insert(c.id, c);
        Ok(())
    }
    async fn put_product(&self, p: Product) -> Result<(), String> {
        self.products.lock().unwrap().insert(p.id, p);
        Ok(())
    }

    async fn update_project(&self, p: Project) -> Result<(), String> {
        self.put_project(p).await
    }
    async fn update_customer(&self, c: Customer) -> Result<(), String> {
        self.put_customer(c).await
    }
    async fn update_product(&self, p: Product) -> Result<(), String> {
        self.put_product(p).await
    }

    async fn delete_project(&self, id: usize) -> Result<(), String> {
        self.projects.lock().unwrap().remove(&id);
        Ok(())
    }
    async fn delete_customer(&self, id: usize) -> Result<(), String> {
        self.customers.lock().unwrap().remove(&id);
        Ok(())
    }
    async fn delete_product(&self, id: usize) -> Result<(), String> {
        self.products.lock().unwrap().remove(&id);
        Ok(())
    }
}
