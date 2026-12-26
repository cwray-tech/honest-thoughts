import { queryParams, type RouteQueryOptions, type RouteDefinition, type RouteFormDefinition } from './../../../../wayfinder'
/**
* @see \App\Http\Controllers\FeedController::__invoke
 * @see app/Http/Controllers/FeedController.php:17
 * @route '/'
 */
const FeedController = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: FeedController.url(options),
    method: 'get',
})

FeedController.definition = {
    methods: ["get","head"],
    url: '/',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\FeedController::__invoke
 * @see app/Http/Controllers/FeedController.php:17
 * @route '/'
 */
FeedController.url = (options?: RouteQueryOptions) => {
    return FeedController.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\FeedController::__invoke
 * @see app/Http/Controllers/FeedController.php:17
 * @route '/'
 */
FeedController.get = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: FeedController.url(options),
    method: 'get',
})
/**
* @see \App\Http\Controllers\FeedController::__invoke
 * @see app/Http/Controllers/FeedController.php:17
 * @route '/'
 */
FeedController.head = (options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: FeedController.url(options),
    method: 'head',
})

    /**
* @see \App\Http\Controllers\FeedController::__invoke
 * @see app/Http/Controllers/FeedController.php:17
 * @route '/'
 */
    const FeedControllerForm = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
        action: FeedController.url(options),
        method: 'get',
    })

            /**
* @see \App\Http\Controllers\FeedController::__invoke
 * @see app/Http/Controllers/FeedController.php:17
 * @route '/'
 */
        FeedControllerForm.get = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: FeedController.url(options),
            method: 'get',
        })
            /**
* @see \App\Http\Controllers\FeedController::__invoke
 * @see app/Http/Controllers/FeedController.php:17
 * @route '/'
 */
        FeedControllerForm.head = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: FeedController.url({
                        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
                            _method: 'HEAD',
                            ...(options?.query ?? options?.mergeQuery ?? {}),
                        }
                    }),
            method: 'get',
        })
    
    FeedController.form = FeedControllerForm
export default FeedController