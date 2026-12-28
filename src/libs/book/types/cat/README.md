# cat

[Category Theory](https://en.wikipedia.org/wiki/Category_theory)-types, or: 
types for 'abstract nonsense.'

## [monoid](monoid.rs): 

> In category theory, a branch of mathematics, a 
[monoid](https://en.wikipedia.org/wiki/Monoid_(category_theory)) (or monoid 
object, or internal monoid, or algebra) (M, μ, η) in a monoidal category 
(𝒞, ⊗, I) is an object M together with two morphisms

* μ: M ⊗ M → M called /multiplication/ (here, `mappend`)
* η: I → M called /unit/ (usually a `From`-impl from the `I`-type)
