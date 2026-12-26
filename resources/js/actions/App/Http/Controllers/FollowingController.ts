import { queryParams, type RouteQueryOptions, type RouteDefinition, type RouteFormDefinition } from './../../../../wayfinder'
/**
* @see \App\Http\Controllers\FollowingController::__invoke
 * @see app/Http/Controllers/FollowingController.php:19
 * @route '/following'
 */
const FollowingController = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: FollowingController.url(options),
    method: 'get',
})

FollowingController.definition = {
    methods: ["get","head"],
    url: '/following',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\FollowingController::__invoke
 * @see app/Http/Controllers/FollowingController.php:19
 * @route '/following'
 */
FollowingController.url = (options?: RouteQueryOptions) => {
    return FollowingController.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\FollowingController::__invoke
 * @see app/Http/Controllers/FollowingController.php:19
 * @route '/following'
 */
FollowingController.get = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: FollowingController.url(options),
    method: 'get',
})
/**
* @see \App\Http\Controllers\FollowingController::__invoke
 * @see app/Http/Controllers/FollowingController.php:19
 * @route '/following'
 */
FollowingController.head = (options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: FollowingController.url(options),
    method: 'head',
})

    /**
* @see \App\Http\Controllers\FollowingController::__invoke
 * @see app/Http/Controllers/FollowingController.php:19
 * @route '/following'
 */
    const FollowingControllerForm = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
        action: FollowingController.url(options),
        method: 'get',
    })

            /**
* @see \App\Http\Controllers\FollowingController::__invoke
 * @see app/Http/Controllers/FollowingController.php:19
 * @route '/following'
 */
        FollowingControllerForm.get = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: FollowingController.url(options),
            method: 'get',
        })
            /**
* @see \App\Http\Controllers\FollowingController::__invoke
 * @see app/Http/Controllers/FollowingController.php:19
 * @route '/following'
 */
        FollowingControllerForm.head = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: FollowingController.url({
                        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
                            _method: 'HEAD',
                            ...(options?.query ?? options?.mergeQuery ?? {}),
                        }
                    }),
            method: 'get',
        })
    
    FollowingController.form = FollowingControllerForm
export default FollowingController