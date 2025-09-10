trait Taxable {
    const TAX_RATE: f64 = 0.2;

    fn amount(&self) -> f64;

    fn set_amount(&mut self, new_amount: f64) -> f64;

    fn double_amount(&self) -> f64 {
        self.set_amount(self.amount() * 2.0)
    }
    fn tax_bill(&self) -> f64 {
        self.amount() * Self::TAX_RATE
    }
}
fn main() {}
