#![no_std]
#![warn(missing_docs)]
//! Core application logic and types.

use heapless::String;
use serde::{Deserialize, Serialize};

/// The different pages in the application info structure
#[derive(Clone, Default, PartialEq, Debug, Serialize, Deserialize)]
pub enum Page {
    /// The home page
    #[default]
    Home, // Was Cover (Pulse)
    /// The about page
    About, // Was Home (Advin info)
    /// The dashboard page
    Dashboard, // Was Work
    /// The contact page
    Contact,
}

/// Type of project
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum ProjectType {
    /// Initial phase
    #[default]
    One,
    /// Second phase
    Two,
    /// Third phase
    Three,
}

impl ProjectType {
    /// Returns all project type variants
    pub fn all() -> [ProjectType; 3] {
        [ProjectType::One, ProjectType::Two, ProjectType::Three]
    }
}

impl core::fmt::Display for ProjectType {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            ProjectType::One => write!(f, "One"),
            ProjectType::Two => write!(f, "Two"),
            ProjectType::Three => write!(f, "Three"),
        }
    }
}

/// Product category
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum CategoryEnum {
    /// Electronic devices
    #[default]
    Electronics,
    /// Apparel
    Clothing,
    /// Literature
    Books,
    /// Other items
    Other,
}

impl CategoryEnum {
    /// Returns all category variants
    pub fn all() -> [CategoryEnum; 4] {
        [
            CategoryEnum::Electronics,
            CategoryEnum::Clothing,
            CategoryEnum::Books,
            CategoryEnum::Other,
        ]
    }
}

impl core::fmt::Display for CategoryEnum {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            CategoryEnum::Electronics => write!(f, "Electronics"),
            CategoryEnum::Clothing => write!(f, "Clothing"),
            CategoryEnum::Books => write!(f, "Books"),
            CategoryEnum::Other => write!(f, "Other"),
        }
    }
}

/// Customer data
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Customer {
    /// Unique ID
    pub id: usize,
    /// Customer name
    pub name: String<64>,
    /// Customer email
    pub email: String<64>,
    /// Active status
    pub active: bool,
}

/// Product data
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Product {
    /// Unique ID
    pub id: usize,
    /// Product name
    pub name: String<64>,
    /// Product price
    pub price: f32,
    /// Product category
    pub category: CategoryEnum,
}

/// Project data
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Project {
    /// Unique ID
    pub id: usize,
    /// Project name
    pub name: String<64>,
    /// Project description
    pub description: String<256>,
    /// Project type classification
    pub project_type: ProjectType,
    /// Is the project expensive?
    pub expensive: bool,
}

/// The shared state of the application
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct AppState {
    /// The currently active page
    pub current_page: Page,
    /// List of projects
    pub projects: heapless::Vec<Project, 16>,
    /// List of customers
    pub customers: heapless::Vec<Customer, 16>,
    /// List of products
    pub products: heapless::Vec<Product, 16>,
    /// Next available ID for new items
    pub next_id: usize,
}

impl AppState {
    /// Creates a new AppState
    pub fn new() -> Self {
        let mut projects = heapless::Vec::new();
        // Pre-populate with dummy data
        let _ = projects.push(Project {
            id: 0,
            name: String::try_from("HyperGrid").unwrap(),
            description: String::try_from(
                "A distributed compute grid for financial modeling, written entirely in Rust.",
            )
            .unwrap(),
            project_type: ProjectType::One,
            expensive: true,
        });

        let _ = projects.push(Project {
            id: 1,
            name: String::try_from("Nebula UI").unwrap(),
            description: String::try_from(
                "An immediate mode GUI library optimized for embedded devices.",
            )
            .unwrap(),
            project_type: ProjectType::Two,
            expensive: false,
        });

        let _ = projects.push(Project {
            id: 2,
            name: String::try_from("ExoStorage").unwrap(),
            description: String::try_from(
                "Next-gen block storage solution with zero-copy caching.",
            )
            .unwrap(),
            project_type: ProjectType::Three,
            expensive: true,
        });

        let mut customers = heapless::Vec::new();
        let _ = customers.push(Customer {
            id: 1,
            name: String::try_from("Alice Corp").unwrap(),
            email: String::try_from("contact@alice.com").unwrap(),
            active: true,
        });

        let mut products = heapless::Vec::new();
        let _ = products.push(Product {
            id: 2,
            name: String::try_from("Quantum Processor").unwrap(),
            price: 999.99,
            category: CategoryEnum::Electronics,
        });

        Self {
            current_page: Page::Home,
            projects,
            customers,
            products,
            next_id: 3,
        }
    }

    /// Sets the current page
    pub fn set_page(&mut self, page: Page) {
        self.current_page = page;
    }

    // --- Projects ---

    /// Adds a new project
    pub fn add_project(
        &mut self,
        name: &str,
        description: &str,
        project_type: ProjectType,
        expensive: bool,
    ) -> Result<(), &'static str> {
        if name.is_empty() {
            return Err("Project name cannot be empty");
        }

        let name_h: String<64> = String::try_from(name).map_err(|_| "Name too long")?;
        let desc_h: String<256> =
            String::try_from(description).map_err(|_| "Description too long")?;

        let project = Project {
            id: self.next_id,
            name: name_h,
            description: desc_h,
            project_type,
            expensive,
        };

        self.projects
            .push(project)
            .map_err(|_| "Project list full")?;
        self.next_id += 1;
        Ok(())
    }

    /// Updates an existing project
    pub fn update_project(
        &mut self,
        id: usize,
        name: &str,
        description: &str,
        project_type: ProjectType,
        expensive: bool,
    ) -> Result<(), &'static str> {
        if name.is_empty() {
            return Err("Project name cannot be empty");
        }

        let project = self
            .projects
            .iter_mut()
            .find(|p| p.id == id)
            .ok_or("Project not found")?;

        let name_h: String<64> = String::try_from(name).map_err(|_| "Name too long")?;
        let desc_h: String<256> =
            String::try_from(description).map_err(|_| "Description too long")?;

        project.name = name_h;
        project.description = desc_h;
        project.project_type = project_type;
        project.expensive = expensive;

        Ok(())
    }

    /// Deletes a project by index
    pub fn delete_project(&mut self, index: usize) {
        if index < self.projects.len() {
            self.projects.remove(index);
        }
    }

    // --- Customers ---

    /// Adds a new customer
    pub fn add_customer(
        &mut self,
        name: &str,
        email: &str,
        active: bool,
    ) -> Result<(), &'static str> {
        if name.is_empty() {
            return Err("Customer name cannot be empty");
        }

        let name_h: String<64> = String::try_from(name).map_err(|_| "Name too long")?;
        let email_h: String<64> = String::try_from(email).map_err(|_| "Email too long")?;

        let customer = Customer {
            id: self.next_id,
            name: name_h,
            email: email_h,
            active,
        };

        self.customers
            .push(customer)
            .map_err(|_| "Customer list full")?;
        self.next_id += 1;
        Ok(())
    }

    /// Updates an existing customer
    pub fn update_customer(
        &mut self,
        id: usize,
        name: &str,
        email: &str,
        active: bool,
    ) -> Result<(), &'static str> {
        if name.is_empty() {
            return Err("Customer name cannot be empty");
        }

        let customer = self
            .customers
            .iter_mut()
            .find(|c| c.id == id)
            .ok_or("Customer not found")?;

        let name_h: String<64> = String::try_from(name).map_err(|_| "Name too long")?;
        let email_h: String<64> = String::try_from(email).map_err(|_| "Email too long")?;

        customer.name = name_h;
        customer.email = email_h;
        customer.active = active;

        Ok(())
    }

    /// Deletes a customer by index
    pub fn delete_customer(&mut self, index: usize) {
        if index < self.customers.len() {
            self.customers.remove(index);
        }
    }

    // --- Products ---

    /// Adds a new product
    pub fn add_product(
        &mut self,
        name: &str,
        price: f32,
        category: CategoryEnum,
    ) -> Result<(), &'static str> {
        if name.is_empty() {
            return Err("Product name cannot be empty");
        }

        let name_h: String<64> = String::try_from(name).map_err(|_| "Name too long")?;

        let product = Product {
            id: self.next_id,
            name: name_h,
            price,
            category,
        };

        self.products
            .push(product)
            .map_err(|_| "Product list full")?;
        self.next_id += 1;
        Ok(())
    }

    /// Updates an existing product
    pub fn update_product(
        &mut self,
        id: usize,
        name: &str,
        price: f32,
        category: CategoryEnum,
    ) -> Result<(), &'static str> {
        if name.is_empty() {
            return Err("Product name cannot be empty");
        }

        let product = self
            .products
            .iter_mut()
            .find(|p| p.id == id)
            .ok_or("Product not found")?;

        let name_h: String<64> = String::try_from(name).map_err(|_| "Name too long")?;

        product.name = name_h;
        product.price = price;
        product.category = category;

        Ok(())
    }

    /// Deletes a product by index
    pub fn delete_product(&mut self, index: usize) {
        if index < self.products.len() {
            self.products.remove(index);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_app_state_new() {
        let state = AppState::new();
        assert_eq!(state.current_page, Page::Home);
        assert!(!state.projects.is_empty());
        assert_eq!(state.next_id, 3);
        // Verify defaults
        assert_eq!(state.projects[0].project_type, ProjectType::One);
        assert_eq!(state.projects[0].expensive, true);
    }

    #[test]
    fn test_add_project_success() {
        let mut state = AppState::new();
        let initial_count = state.projects.len();
        let result = state.add_project("New", "Desc", ProjectType::Two, true);
        assert!(result.is_ok());
        assert_eq!(state.projects.len(), initial_count + 1);

        let last_project = state.projects.last().unwrap();
        assert_eq!(last_project.name, "New");
        assert_eq!(last_project.description, "Desc");
        assert_eq!(last_project.project_type, ProjectType::Two);
        assert_eq!(last_project.expensive, true);
    }

    #[test]
    fn test_add_project_empty_name() {
        let mut state = AppState::new();
        let result = state.add_project("", "Desc", ProjectType::Three, false);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "Project name cannot be empty");
    }

    #[test]
    fn test_update_project_success() {
        let mut state = AppState::new();
        let id = state.projects[0].id;
        let result = state.update_project(
            id,
            "Updated Name",
            "Updated Desc",
            ProjectType::Three,
            false,
        );
        assert!(result.is_ok());

        let project = state.projects.iter().find(|p| p.id == id).unwrap();
        assert_eq!(project.name, "Updated Name");
        assert_eq!(project.description, "Updated Desc");
        assert_eq!(project.project_type, ProjectType::Three);
        assert_eq!(project.expensive, false);
    }

    #[test]
    fn test_update_project_not_found() {
        let mut state = AppState::new();
        let result = state.update_project(999, "Name", "Desc", ProjectType::One, true);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "Project not found");
    }

    #[test]
    fn test_delete_project_valid() {
        let mut state = AppState::new();
        let initial_count = state.projects.len();
        state.delete_project(0);
        assert_eq!(state.projects.len(), initial_count - 1);
        // Verify the first project is now the one that was previously second
        assert_eq!(state.projects[0].id, 1);
    }

    #[test]
    fn test_delete_project_out_of_bounds() {
        let mut state = AppState::new();
        let initial_count = state.projects.len();
        state.delete_project(100); // Index out of bounds
        assert_eq!(state.projects.len(), initial_count);
    }
    #[test]
    fn test_add_customer_success() {
        let mut state = AppState::new();
        let initial_count = state.customers.len();
        let result = state.add_customer("Bob", "bob@example.com", false);
        assert!(result.is_ok());
        assert_eq!(state.customers.len(), initial_count + 1);

        let last = state.customers.last().unwrap();
        assert_eq!(last.name, "Bob");
        assert_eq!(last.email, "bob@example.com");
        assert_eq!(last.active, false);
    }

    #[test]
    fn test_update_customer_success() {
        let mut state = AppState::new();
        let id = state.customers[0].id;
        let result = state.update_customer(id, "Alice Updated", "new@alice.com", false);
        assert!(result.is_ok());

        let customer = state.customers.iter().find(|c| c.id == id).unwrap();
        assert_eq!(customer.name, "Alice Updated");
        assert_eq!(customer.email, "new@alice.com");
        assert_eq!(customer.active, false);
    }

    #[test]
    fn test_delete_customer() {
        let mut state = AppState::new();
        let initial_count = state.customers.len();
        state.delete_customer(0);
        assert_eq!(state.customers.len(), initial_count - 1);
    }

    #[test]
    fn test_add_product_success() {
        let mut state = AppState::new();
        let initial_count = state.products.len();
        let result = state.add_product("New Gadget", 49.99, CategoryEnum::Other);
        assert!(result.is_ok());
        assert_eq!(state.products.len(), initial_count + 1);

        let last = state.products.last().unwrap();
        assert_eq!(last.name, "New Gadget");
        assert_eq!(last.price, 49.99);
        assert_eq!(last.category, CategoryEnum::Other);
    }

    #[test]
    fn test_update_product_success() {
        let mut state = AppState::new();
        let id = state.products[0].id;
        let result = state.update_product(id, "Quantum v2", 1500.00, CategoryEnum::Books);
        assert!(result.is_ok());

        let product = state.products.iter().find(|p| p.id == id).unwrap();
        assert_eq!(product.name, "Quantum v2");
        assert_eq!(product.price, 1500.00);
        assert_eq!(product.category, CategoryEnum::Books);
    }

    #[test]
    fn test_delete_product() {
        let mut state = AppState::new();
        let initial_count = state.products.len();
        state.delete_product(0);
        assert_eq!(state.products.len(), initial_count - 1);
    }

    #[test]
    fn test_set_page() {
        let mut state = AppState::new();
        state.set_page(Page::Dashboard);
        assert_eq!(state.current_page, Page::Dashboard);
    }

    #[test]
    fn test_project_type_display() {
        use core::fmt::Write;
        let mut s = String::<32>::new();
        write!(s, "{}", ProjectType::One).unwrap();
        assert_eq!(s, "One");
        s.clear();
        write!(s, "{}", ProjectType::Two).unwrap();
        assert_eq!(s, "Two");
        s.clear();
        write!(s, "{}", ProjectType::Three).unwrap();
        assert_eq!(s, "Three");
    }

    #[test]
    fn test_project_type_all() {
        let all = ProjectType::all();
        assert_eq!(all.len(), 3);
        assert!(all.contains(&ProjectType::One));
        assert!(all.contains(&ProjectType::Two));
        assert!(all.contains(&ProjectType::Three));
    }

    #[test]
    fn test_category_display() {
        use core::fmt::Write;
        let mut s = String::<32>::new();
        write!(s, "{}", CategoryEnum::Electronics).unwrap();
        assert_eq!(s, "Electronics");
        s.clear();
        write!(s, "{}", CategoryEnum::Clothing).unwrap();
        assert_eq!(s, "Clothing");
        s.clear();
        write!(s, "{}", CategoryEnum::Books).unwrap();
        assert_eq!(s, "Books");
        s.clear();
        write!(s, "{}", CategoryEnum::Other).unwrap();
        assert_eq!(s, "Other");
    }

    #[test]
    fn test_category_all() {
        let all = CategoryEnum::all();
        assert_eq!(all.len(), 4);
        assert!(all.contains(&CategoryEnum::Electronics));
        assert!(all.contains(&CategoryEnum::Clothing));
        assert!(all.contains(&CategoryEnum::Books));
        assert!(all.contains(&CategoryEnum::Other));
    }

    #[test]
    fn test_add_project_limits() {
        let mut state = AppState::new();
        // Test name too long
        let long_name = "a".repeat(65);
        let result = state.add_project(&long_name, "Desc", ProjectType::One, true);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "Name too long");

        // Test description too long
        let long_desc = "a".repeat(257);
        let result = state.add_project("Name", &long_desc, ProjectType::One, true);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "Description too long");
    }

    #[test]
    fn test_add_customer_limits() {
        let mut state = AppState::new();
        // Test name too long
        let long_name = "a".repeat(65);
        let result = state.add_customer(&long_name, "email@example.com", true);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "Name too long");

        // Test email too long
        let long_email = "a".repeat(65);
        let result = state.add_customer("Name", &long_email, true);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "Email too long");

        // Empty check
        let result = state.add_customer("", "email", true);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "Customer name cannot be empty");
    }

    #[test]
    fn test_add_product_limits() {
        let mut state = AppState::new();
        // Test name too long
        let long_name = "a".repeat(65);
        let result = state.add_product(&long_name, 10.0, CategoryEnum::Other);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "Name too long");

        // Empty check
        let result = state.add_product("", 10.0, CategoryEnum::Other);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "Product name cannot be empty");
    }

    #[test]
    fn test_capacity_limits() {
        use core::fmt::Write;
        let mut state = AppState::new();
        // Fill projects
        // Currently has 3. capacity is 16. need 13 more.
        for i in 0..13 {
            let mut name = String::<64>::new();
            write!(name, "P{}", i).unwrap();
            state
                .add_project(&name, "Desc", ProjectType::One, false)
                .unwrap();
        }
        assert_eq!(state.projects.len(), 16);
        let result = state.add_project("Overflow", "Desc", ProjectType::One, false);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "Project list full");

        // Validate customers matches capacity
        let mut state_c = AppState::new();
        // Currently 1. capacity 16. need 15 more.
        for i in 0..15 {
            let mut name = String::<64>::new();
            write!(name, "C{}", i).unwrap();
            state_c.add_customer(&name, "email", true).unwrap();
        }
        assert_eq!(state_c.customers.len(), 16);
        let result = state_c.add_customer("Overflow", "email", true);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "Customer list full");

        // Validate products matches capacity
        let mut state_p = AppState::new();
        // Currently 1. capacity 16. need 15 more.
        for i in 0..15 {
            let mut name = String::<64>::new();
            write!(name, "P{}", i).unwrap();
            state_p
                .add_product(&name, 10.0, CategoryEnum::Other)
                .unwrap();
        }
        assert_eq!(state_p.products.len(), 16);
        let result = state_p.add_product("Overflow", 10.0, CategoryEnum::Other);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "Product list full");
    }
}
